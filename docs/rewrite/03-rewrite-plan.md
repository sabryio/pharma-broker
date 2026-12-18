> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Rewrite plan: Laravel for Rust + whatsclaw + oRPC

## 1. "laravel rust" resolves to a real framework

Sabry's phrase is not a layering metaphor and not a personal shorthand. It names
**Laravel for Rust**:

- crate `laravel-rust` **0.4.0**, 267k downloads, repository `github.com/laravel/rust-framework`,
  owned by the `laravel` GitHub org, docs at `laravel.com/rust/docs`, homepage `laravel.com/rust`.
- "A full-stack Rust web framework... built on Axum and Tokio", beta before 1.0, requires Rust 1.99+.
- Application skeleton: `github.com/laravel/rust` (library always named `app`), created with
  `laravel new --rust` after `curl -fsSL https://laravel.com/install.sh | sh` (CLI 0.5.5).
- App shape: `src/app.rs` (`Application::configure()`), `src/routes/{web,api,channels}.rs`,
  `src/http/handlers/`, `src/http/middleware/`, `src/models/`, `src/jobs/`, `src/actions/`,
  `src/services/`, `database/migrations/*.rs`, `src/config/`, `resources/js` (Inertia + React + TS +
  Tailwind + Vite by default), `laravel migrate`, `laravel dev`, `laravel route:list`, `/up` health.
- Its own conventions: `#[model]` models with typed columns, `create!`/`update!`, `Valid<T>` input
  structs with `#[validate]`, `#[job]` + `Queueable`, policies, factories, `laravel::now()`.

If Sabry meant something else (a private repo, or a Laravel-style layering he invented for whatsclaw),
the plan's substance does not change: the server is one Rust binary in layers of routes → handlers →
actions → models → migrations, behind an ingest port and an oRPC contract. What changes is the
vocabulary and the file layout. Nothing in this plan depends on the framework beyond that.

## 2. Target architecture

```
WhatsApp  ──►  whatsclaw (sessions, queue, webhooks)
                   │  POST /webhooks/whatsclaw   (HMAC + replay window)
                   ▼
        pharma-broker server  (Laravel for Rust, one binary)
          routes/webhooks.rs ─► handlers/whatsclaw_webhooks.rs
                   │  dedupe on whatsclaw message id (unique index)
                   │  persist `messages`
                   ▼
          jobs/parse_message.rs  (queue: database, retries)
                   │  Arabic parse (deterministic now, AI model next)
                   ▼
          listings (offer | request)  ──►  jobs/match_listings.rs
                   │                            │
                   ▼                            ▼
          api.rs: oRPC procedures        matches + review queue
                   ▲                            │
                   │  one TS contract           ▼
          React 19 SPA (RTL, Arabic)   operator alert via whatsclaw send
```

One contract, one client: `frontend/src/contract` (zod schemas + oRPC router types) is the only
definition of the API; the Rust handlers implement exactly those paths and shapes; a contract test
asserts the server matches the document.

## 3. Repo layout after the rewrite

```
server/                     new Laravel for Rust app (replaces core/ and bridge/)
  src/app.rs                Application::configure, routes, middleware, migrations
  src/routes/{web,api,webhooks}.rs
  src/http/handlers/        resource handlers: messages, listings, matches, review_queue, sessions
  src/http/middleware/      verify_whatsclaw_signature
  src/models/               message, listing, match, review_item, group, medication
  src/jobs/                 parse_message, match_listings, notify_match
  src/actions/              ingest, parse, match
  src/services/whatsclaw.rs whatsclaw client (send, queue status, session status, groups)
  database/migrations/      the 20 SeaORM tables, rewritten forward-only
  crates/                   kept as workspace members: ai-client, agentjson, pharma-analysis
frontend/                   stays; gains src/contract and swaps axios modules for oRPC
docs/rewrite/               this plan
postgres/, docker-compose   kept, minus the bridge service
```

Deleted: `bridge/`, `proto/`, `core/` (after porting), `core/src/grpc`, the `BridgeClient` path.

## 4. Phases, each one landable on its own

**Phase 0 — skeleton + first vertical slice (this run).** Laravel for Rust app under `server/`,
Postgres/SQLite config, whatsclaw ingest port with a signature-checking webhook route, persistent
dedupe, `messages` and `listings` tables, a deterministic Arabic parser job that turns a group
message into an offer or a request, `GET /api/listings` implementing the oRPC contract, a React page
in Arabic RTL that lists them, and tests at each seam. Gate: `cargo check`/`cargo test`, `npm run
types:check`, and a real request through the webhook landing in the UI.

**Phase 1 — schema and models.** Port the 20 migrations to Laravel migrations and the entities to
`#[model]` structs; one data migration for an existing database. Gate: `laravel migrate` on a copy of
production data plus model tests.

**Phase 2 — AI parsing.** Port `ai-client` + `PharmaParser` (prompts, schema, retry, circuit breaker)
into `services/` and `jobs/parse_message.rs`, replacing the deterministic parser behind the same
trait. Gate: the same messages parsed by old core and new server agree on a fixed corpus.

**Phase 3 — matching.** Port the matching modules in dependency order (Arabic, fuzzy, FTS,
concentration/form, validator, scorer, ensemble, calibration, thresholds, auto-approve), each with
its unit tests carried over. Gate: score parity on a recorded corpus.

**Phase 4 — outbound.** whatsclaw client: text send, contact card, queue status, audit rows;
operator alert on a confirmed match; our own outbound pacing. Gate: a match notification lands on a
real number through whatsclaw, and the audit trail records the queue id and final status.

**Phase 5 — frontend.** Move the 13 routes onto the oRPC contract one at a time, Arabic + RTL,
replacing axios modules; live updates via polling first, then Laravel broadcasting if it earns its
keep. Gate: each route typechecks against the contract and its e2e spec passes.

**Phase 6 — cutover.** docker-compose without the bridge, Taskfile rewritten, docs updated,
`core/` and `bridge/` deleted, README replaced. Gate: a clean machine runs `docker compose up` and
processes a message end to end.

## 5. Decisions and risks

- **Inertia vs oRPC.** The framework ships Inertia + React. Sabry's standing rule is one shared
  contract, oRPC "زي الباقي". So: the SPA keeps TanStack Router and talks to the server only through
  the oRPC contract; Inertia stays installed but unused except, if we want it, for auth pages.
- **whatsclaw contract is unread.** Everything inbound and outbound sits behind ports with a fake
  transport speaking the documented subset, so the slice runs today and only the adapter changes
  when the contract arrives. See `02-whatsclaw-gap.md`.
- **Framework is beta.** 0.4.0, pre-1.0, APIs may break. Pin the exact version, keep the framework
  touch surface small (routes, models, jobs, validation) and the domain logic in plain Rust so a
  breaking release is a mechanical fix.
- **Beta status is why the crate's bundled docs are the reference**, not the PHP Laravel docs: the
  skeleton ships `.agents/skills/` telling you to read the versioned markdown inside the crate.
- **Rust 1.99+.** Installed toolchain here is 1.100.1, which satisfies it.

## Authentication (built)

- A real login: `GET /login` renders an Arabic RTL form with a CSRF field, `POST /login` calls the
  framework's `Auth::attempt` with a five-a-minute throttle, `POST /logout` clears the session.
- The first user is created by a **console command**, not a setup page: `user:create`, with the
  password read from an environment variable (`PHARMA_USER_PASSWORD`) when there is no terminal, so
  it never lands in a shell history. The password column hashes with bcrypt; nothing stores plaintext.
- `GET /listings` and `GET /media/messages/{message}` both sit behind `Authenticate`; guests are
  redirected to the login page.
- The whatsclaw session key stays in server config. The browser only ever reads bytes this server
  already holds, through the authenticated media route; `storage/` is not web-served.
- When the send path is built: key from config only, never from a request, and the route returns
  whatsclaw's id so a receipt can be matched later.
