# Working on pharma-broker

## Layout

- `server/` - the Rust rewrite (Laravel for Rust 0.4.0, library crate `app`).
- `frontend/` - the React app the user keeps: its pages, components and theme stay as they are.
- `frontend/contract/` - the oRPC contract: the single definition of every route the server
  answers and the app calls.

## CODE-QUALITY

- `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` are clean before a
  slice counts as done.
- No dead code and no unused dependency: a slice that makes a name or a crate unused removes it in
  the same slice, and `Cargo.toml` has no dependency nothing imports.
- The bar is `cargo test` across all targets, never `--lib`, and the whole `vitest run`, never one
  file: a slice is not green until the entire suite is. `--lib` once hid an integration test
  asserting a retired table and a route the rewrite had dropped.
- TypeScript is typechecked in **both** trees, not one: `tsc -b --noEmit` in `frontend/` and
  `npm run types:check` in `server/`. They have separate tsconfigs, so one command says nothing about
  the other, and `server/vite.config.ts` is the file only the second one reads. The server step is
  named `types:check (server)` so a red points at the file rather than at "the web step".
- Every test must be able to fail. Say for each new test what would make it red; if you cannot name
  that, the test is decoration and does not go in.
- No rule in two places: if the same logic exists in the domain and in SQL, or in a handler and in
  a guard, the slice that touches it collapses it to one place and says where.
- Migrations are edited in place - never added, never deleted - and the schema is 3NF with no
  column nothing reads.
- No English sentence from the Rust API: codes plus parameters on the wire, Arabic and English text
  in the web layer.
- Nothing half-wired: if a route, a screen or a field cannot work yet, it gets a function that says
  so, or it does not exist. A stub that pretends to work is worse than an absent one.

## Types: zod owns the shape

- A shape is defined once, in `frontend/contract/src/contract.ts`, as a zod schema. The TypeScript
  type is `z.infer` of that schema and is exported beside it, so the name and the shape live in the
  same place.
- A hand-written `interface` that mirrors a schema is a bug, and so is the same shape declared twice
  in two files because the second file could not see the first. Import the inferred type.
- A page may need something narrower than the wire shape - a form's draft state, a table's view model.
  That is fine when it is *derived* (`Pick`/`Omit` of the inferred type plus the page's own fields)
  and the file says what it is. It is not fine when it restates the wire shape under a new name.
- Two carve-outs, both deliberate:
  - the discriminated unions in the legacy `schema/match-review.ts` and `schema/supervision.ts` are
    written out rather than inferred while those screens are still to be rewritten - they are clearer
    that way, and they are not ours to reshape until the screen moves to the contract;
  - third-party shapes (the TanStack table column defs, the router's generated `routeTree`) are not
    ours to infer.

## Ground truth

- The whatsclaw contract documents in `docs/whatsclaw/` are the only source for whatsclaw shapes.
- The whatsclaw session key stays on the server: media goes to the browser through
  `/media/messages/{message}`, never from the gateway, and the send path reads its key from config.
- No secret in the tree.

## Editing a baseline, and the database that does not notice

Migrations are edited in place while this project is in development, which is right and which leaves
one trap: on a database that already exists, an edited baseline changes no version number, so
`migrate` reports success and the old schema stays. The test harness is safe from this - the framework
fingerprints the build and rebuilds its slot whenever the crate recompiles, and a migration edit
recompiles - but a persistent database is not: the dev file, and the container's Postgres volume.

`schema:check` closes that. `build.rs` hashes the names and bytes of every migration source into the
binary, the command records that fingerprint in a `schema_fingerprints` row the first time it runs,
and every later run compares. A mismatch exits non-zero and says to recreate the database; a database
with no recorded fingerprint gets its own line, because "records nothing" and "records something else"
are different facts and the log should not claim a difference it did not measure.

```sh
cd server
cargo run -- migrate
cargo run -- schema:check     # exit 1 means: this database was built from different sources
```

The container runs both, in that order, in the one-shot `migrate` service, so a volume built from an
older tree fails the service rather than starting the server on a stale schema.

## The Postgres pass

The suite runs on SQLite, and one defect hid behind that: a duplicate check that only held where ids
are assigned at commit under a single writer. The rule was fixed to be engine-independent (a unique
index), but "it holds on both" is a belief until it is run on the second engine.

This box has the Postgres **client** (`psql`, `createdb`, libpq 14) and no server, no docker, and no
sudo, so the pass needs a server from elsewhere. The app is already driver-agnostic - `laravel-rust`
is built with `database-postgres` and `database-sqlite`, and the connection string picks - so the
whole pass is an environment variable:

```sh
# Against a Postgres you control, on an empty database:
cd server
DATABASE_URL='postgres://user:pass@host:5432/pharma_broker_check?sslmode=require' \
  cargo run -- migrate

DATABASE_URL='postgres://user:pass@host:5432/pharma_broker_check?sslmode=require' \
  cargo test --test whatsclaw_ingest
```

Two things to know before running it: the test harness sets its own `DATABASE_URL` in
`src/testing.rs`, so the override belongs there (or in `.env.testing`) rather than only on the command
line; and every case shares one database, so run it on a database nobody else is using, then drop it.

## Containers

The rewrite ships as five services from two images: `docker-compose.yaml` at the repo root.
It is named `.rewrite` on purpose while the original tree's `docker-compose.yaml` is still in the
repository; when the original goes, this becomes `docker-compose.yaml`.

What the compose runs, and the two things that are easy to get wrong:

- **postgres**, then a one-shot **migrate** from the server image, then **server** and **worker** from
  the same image with different commands, then **web** (nginx) as the only published port, and it is
  published on loopback only: `127.0.0.1:8090`. An unconfigured first run answers this machine and
  nothing else.
- The **worker is not optional**. Readings are queued; with no `queue:work` the app accepts every
  delivery, stores it, and reads none, and every screen still looks healthy.
- The **model** comes from Docker Model Runner on the host. The `models:` block injects its endpoint
  into `AI_BASE_URL` and its name into `AI_MODEL`, which are the variables the app already reads, and
  sets `--reasoning-budget 0`. The path is `/engines/v1`, not `/v1`; a wrong path looks like a model
  that is down. Containers reach the host through `extra_hosts: host.docker.internal:host-gateway`.

Running it, on a machine that has Docker (this sandbox has neither Docker nor a route to the host):

The `.env` that compose reads sits next to the compose file, and the repo's root `.env.example` is
the *original* tree's (Go bridge) - do not copy it. Write the root `.env` by hand with five values:
`POSTGRES_PASSWORD`, and `WHATSCLAW_BASE_URL`, `WHATSCLAW_SESSION_KEY`, `WHATSCLAW_WEBHOOK_SECRET`,
`WHATSCLAW_OPERATOR_JID`, whose names and shapes are the last four lines of `server/.env.example`. All
five reach the containers through the compose file; nothing is read from `server/.env` inside a
container.

```sh
docker compose up --build -d
docker compose logs -f server worker

# the first real smoke test, described under "The first smoke test" below.
```

Nothing in this file has been built or run: the sandbox that wrote it has no Docker binary, no
socket, and no route to the host's Model Runner. Treat the compose and both Dockerfiles as reviewed
but unproven until someone runs the sequence above.

### Running whatsclaw in a container

`127.0.0.1:8090:80` is reachable from this machine and nowhere else. A whatsclaw running as a process
on the host posts to `http://127.0.0.1:8090/webhooks/whatsclaw` unchanged. A whatsclaw running in a
**container** on the same host cannot: `host.docker.internal` resolves to the docker bridge gateway,
not to loopback, so a socket bound to `127.0.0.1` refuses it and the webhook stops working while the UI
keeps loading. Two ways to widen it, and they differ in who can reach the endpoint.

1. **Publish on the bridge gateway instead** - override `ports` to `172.17.0.1:8090:80` (that address
   is the `bridge` network's `Gateway` in `docker network inspect bridge`; `172.17.0.1` is the
   default), and whatsclaw posts to `http://172.17.0.1:8090/webhooks/whatsclaw`. Exposes the port to
   every container on that docker network. Nothing off the machine.
2. **Put whatsclaw on this project's network** - `docker network connect pharma-broker-rewrite_default
   whatsclaw`, or add that network to whatsclaw's own service, and it posts to
   `http://web/webhooks/whatsclaw`. Exposes nothing new: no host port, and only containers that joined
   this project can reach it.

Choose 2 whenever whatsclaw is also a container on this machine. It exposes nothing, and it takes the
address out of the configuration - the hostname is the service name this compose already defines, so
the URL survives the machine's IP changing. Choose 1 only when whatsclaw is managed outside this
project's compose and cannot be given a network, because 1 opens 8090 on the docker bridge for every
container on it, including other projects'.

Never publish `0.0.0.0:8090`. That puts the API and the webhook receiver on whatever network the
machine happens to be attached to, before anything is configured.

### What the webhook checks by itself

The bind is not the webhook's protection. `POST /webhooks/whatsclaw` sits behind
`verify_whatsclaw_signature` (`server/src/http/middleware/whatsclaw_signature.rs`):
`X-Whatsclaw-Signature: v1=<hex>` must be an HMAC-SHA256 over `"<X-Whatsclaw-Timestamp>.<raw body>"`
keyed with `WHATSCLAW_WEBHOOK_SECRET`, and the timestamp must be within five minutes, plus thirty
seconds of tolerated clock skew. Measured against a running server:

| request | answer |
| --- | --- |
| correct signature | 200 `{"status":"accepted"}` |
| no signature headers | 401 |
| signature computed from a different secret | 401 |
| signature computed with an empty key | 401 |
| correct signature, timestamp ten minutes old | 401 |

The secret also cannot be empty by accident: the app refuses to boot when `WHATSCLAW_WEBHOOK_SECRET` is
unset or empty, with `the environment is invalid: WHATSCLAW_WEBHOOK_SECRET is required, but isn't set`.
So there is no state where the HMAC runs on an empty key and every delivery is forgeable. In compose
that variable comes from `.env`; leaving it out stops `migrate` and `server` at boot instead of
starting an unauthenticated endpoint.

### The first smoke test

The ping endpoint is not it. Ping exercises one route and says nothing about the route deliveries
actually take, so a green ping and a webhook that rejects everything look the same.

The first real test is one synthetic delivery through the real path: from the host, `POST` a signed
`message.received` delivery to `http://127.0.0.1:8090/webhooks/whatsclaw` carrying a post whose
expected reading you already know - a real offer or request, written down before you send it. Then
check, in order: 200 on the delivery; the message in Raw Messages; the reading in AI Health, and that
it says what you expected from that text; the matcher run from the Matches screen; and the pairing on
the Matches screen. The worker has to be up for the reading, and the model has to be reachable from
inside the container, so this one delivery tests the webhook, the queue and the model together - which
is the set that fails on a first run.

### If the first run fails, it is one of these four

Written down so the first person to run the compose can tell which failure they are looking at from
the error itself, rather than by bisecting the stack.

**1. `migrate` exits non-zero on a Postgres type or default.**
Look for: `ERROR: type "..." does not exist`, `column ... cannot be cast automatically`, or
`null value in column ... violates not-null constraint` during a `create table`.
Means: the migrations have only ever run on SQLite. Postgres is their second engine, and a type, a
default or an index definition that SQLite tolerated does not carry over. The fix belongs in the
baseline migration that owns the table, not in a new one. The server never starts, because it waits
for `migrate` to complete - so the UI will simply be absent.

**2. The model is unreachable from inside the container.**
Look for: readings failing with `AI_BASE_URL is not set`, a connection refused to
`host.docker.internal:12434`, or an HTTP 404 from the model - and, on the AI-health screen, the
"Nothing is reading the queue" card if the worker is the missing piece instead.
Means: one of three things - Model Runner is not enabled in Docker Desktop, the container has no
`host.docker.internal` route (check `extra_hosts: host.docker.internal:host-gateway`), or the base URL
lost its `/engines/v1`. The 404 is the one that looks like a dead model and is a path.

**3. The web image fails at `npm ci`.**
Look for: `npm error code ENOENT ... /app/contract/package.json`, or a missing `@contract` module in
the vite build.
Means: the `contract` workspace is a sibling directory that has to be copied before `npm ci` runs, and
a clean checkout is the only place that shows it. The fix is in the frontend Dockerfile's copy order,
not in the lockfile.

**4. A WHATSCLAW variable is missing from `.env`.**
Look for: `the environment is invalid: WHATSCLAW_WEBHOOK_SECRET is required, but isn't set` (or the same
line naming `WHATSCLAW_BASE_URL` or `WHATSCLAW_SESSION_KEY`), printed by `migrate` before anything else
runs, with the server never starting.
Means: an unset variable, or one set to empty. The secret has no default on purpose - a default secret
would be a published one, and the webhook verifies an HMAC with it.

A fifth thing that is not a failure but looks like one: the app starts, serves the UI, accepts a
webhook and produces nothing. That is the worker not running, and the AI-health screen says so in
words. It is not on this list because the screen already names it.
