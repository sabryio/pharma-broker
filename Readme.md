<p align="center">
  <img src="assets/logo.png" alt="PharmaBroker Logo" width="200"/>
</p>

<h1 align="center">🏥 PharmaBroker</h1>

<p align="center">
  <strong>🌍 Medication trading for Egyptian WhatsApp groups, read and paired for you</strong>
</p>

<p align="center">
  <em>Pharmacists post what they have and what they need in group chats. PharmaBroker reads those posts and puts the two sides in front of a person.</em>
</p>

<p align="center">
  <a href="https://www.rust-lang.org"><img src="https://img.shields.io/badge/Rust-1.99+-DEA584?style=flat-square&logo=rust&logoColor=white" alt="Rust"></a>
  <a href="https://react.dev"><img src="https://img.shields.io/badge/React-19-149ECA?style=flat-square&logo=react&logoColor=white" alt="React"></a>
  <a href="https://www.postgresql.org"><img src="https://img.shields.io/badge/PostgreSQL-17-336791?style=flat-square&logo=postgresql&logoColor=white" alt="PostgreSQL"></a>
  <a href="https://www.sqlite.org"><img src="https://img.shields.io/badge/SQLite-dev%20box-003B57?style=flat-square&logo=sqlite&logoColor=white" alt="SQLite"></a>
  <a href="server/LICENSE.md"><img src="https://img.shields.io/badge/License-MIT-green?style=flat-square" alt="License"></a>
</p>

<p align="center">
  <a href="#-screens">Screens</a> •
  <a href="#-architecture">Architecture</a> •
  <a href="#-the-life-of-one-message">Pipeline</a> •
  <a href="#-matching">Matching</a> •
  <a href="#-running-it">Running it</a> •
  <a href="#-http-api">API</a>
</p>

## Before putting this on a network

The API is behind a session: every `/api` route answers `401` without a login, and the whatsclaw webhook
is guarded by its own HMAC signature. Three things the deploy has to get right:

- **The app must see `https` itself**, not merely sit behind a proxy that terminates TLS. The session
  cookie's `Secure` flag comes from the URL scheme the application sees, so behind a terminating proxy
  that forwards plain HTTP the cookie goes out without `Secure` on a site served over TLS.
- `APP_KEY` and `WHATSCLAW_SESSION_KEY` come from the environment, never the tree.
- The first user is created with `cargo run -- user:create --name "..." --email "..."`, reading the
  password from `PHARMA_USER_PASSWORD` so it never lands in a shell history or a process list.

## Handing this repository over

A full `git bundle` is about 25 MB, over what most chat tools accept, because the history still holds
the marketing images the tree no longer contains. The tree alone is small: `git archive --format=tar.gz
develop` is about 2 MB. Hand over the archive unless the history itself is what is wanted.

---

## 📖 What this is

A pharmacy in Egypt buys and sells stock in WhatsApp groups. The posts are short and informal: a name
in Arabic, sometimes misspelled, a quantity, a price, "متاح" for an offer or "مطلوب" for a request.
Nothing about them is structured.

PharmaBroker sits behind those groups. A linked WhatsApp session hands it every post, a model reads
each one into an offer or a request, and a second pass asks the model which open posts belong together
and why. The pharmacist gets a screen with the pairs and either confirms or rejects each one. Nothing
is decided for them, and every decision is recorded with the person who made it.

Two rules shape the code:

- **The model is the only reader.** There is no rule engine that pulls a name and a strength out of
  the text beside it. A post the model cannot read is a failed reading with an error on it, never a
  guess dressed as a reading.
- **A post is read once.** A retried delivery, a reparse, or a sweep picking up a row whose first
  attempt died half way must not write a second reading or a second offer, because a duplicate is a
  real row in the shop's data that somebody then has to explain.

The app is `server/` (Rust, session-authenticated JSON API, webhook inbox, queue jobs) and `frontend/`
(React SPA). `bridge/` and `core/` are the original Go + Rust tree, still in the repository and no
longer what ships; see [The original tree](#-the-original-tree).

---

## 🖼️ Screens

Every screen below is a real capture of this tree: the SPA built with `npm run build`, served by
`vite preview`, signed in, against the demo database (`cargo run -- db:seed demo`) with 5 offers, 6
requests and 11 messages. The app's own palette is dark, so the screenshots are dark. The interface is
English and left to right; the shop's data is Arabic and renders right to left inside its own cells.

The decision screens are not empty states: the matcher was run from the matches page, which paired six
of the twelve open posts, and one pairing was then reviewed and confirmed with a note in the review
queue. So the audit feed holds one real decision made by the signed-in person, the dashboard's match
rate reads 1 of 1 reviewed, and the review queue shows the five that are still waiting. Nothing was
seeded to make them look busy - the demo seeder deliberately seeds no pairings and no decisions,
because the feed is what people decided and a seeded decision would be a record of something nobody
did.

### Sign in

![Sign in: one card, the shop's name and the two fields](docs/screenshots/login.jpg)

The server renders this page, not the SPA, and it owns the session cookie. The app's own client sends
a 401 to `/login?next=` so a session that expires mid-screen lands back where it was.

### Dashboard

![Dashboard: five offers, six requests, one pairing confirmed](docs/screenshots/dashboard.jpg)

Every count comes from the same tables the lists read. Offers and requests recorded, matches waiting
for a person, and how many of the stored messages have not been read.

### Offers

![Offers: five offers with their medication and status](docs/screenshots/offers.jpg)

The "Why" column in this capture holds the same sentence on every row, and that is the stand-in
speaking, not the product: the reasons are the configured model's words, and this capture was taken
with a stand-in on `127.0.0.1` because no model is reachable from the box it was taken on. Everything
else on the screen - the run, the pairings, the statuses - is real.

The sell side. Each row is a post the model read as an offer, with the medication as it was spelled
and the groups it was seen in. "see the pairs" opens the matches this offer takes part in.

### Requests

![Requests: six requests with their medication and status](docs/screenshots/requests.jpg)

The buy side, the same way round: what the shop needs, its status, and the pairs it belongs to.

### Matches

![Matches: six pairings from one run of the matcher, one confirmed](docs/screenshots/matches.jpg)

The screen is empty until the matcher runs, and it says so rather than showing a blank table. Running
it needs a model: the pairing is the model's answer, and with no model configured there is nothing to
show. The demo database is seeded without matches on purpose, so this is what a fresh install looks
like.

### Review queue

![Review queue: five pairings waiting, and the medication spellings](docs/screenshots/review-queue.jpg)

Where a pharmacist confirms or rejects a proposed pair. Below it, the spellings each medication goes
by, which is how two ways of writing one drug become one medication.

### Raw messages

![Raw messages: the eleven stored posts, in Arabic, with their status](docs/screenshots/raw-messages.jpg)

Every post as it arrived, with its group, sender, how many items it produced and whether it was read.
"Fix Failed" is for the posts whose reading failed.

### Groups

![Groups: the one group the session reads](docs/screenshots/groups.jpg)

The conversations this install reads. A group that is not here is not read.

### Priority medications

![Priority medications: two medications watched first](docs/screenshots/priority-medications.jpg)

The medications the shop cares about first. A priority with no date says it has been one from the
beginning rather than pretending it started today.

### AI supervision

![AI supervision: one decision made, five still waiting](docs/screenshots/supervision.jpg)

What the app decided and who decided it. Zeroes here mean nothing has been reviewed yet, not that the
counters are broken.

### Audit

![Audit: the decision log, with the first decision on it](docs/screenshots/audit.jpg)

One line per decision, newest first. Confirming or rejecting a match writes the first line.

### AI health

![AI health: no model configured, and the last reading that succeeded](docs/screenshots/ai-health.jpg)

Whether posts are being read and whether a model is doing it. "No model configured" is the honest
answer on a box with no `AI_BASE_URL`: messages still arrive and are stored, and nothing new is read.

Two screens that used to be listed here - **AI Parsing** and **Debug recordings** - are gone from the
tree, with the core and the Go bridge they talked to (`efa50aa`). Nothing they showed has a
replacement: the approval checkpoint is Matches, and the pipeline trace the debug screen drew has no
writer and no table, so building it is a thing to do rather than a screen to point somewhere else.

---

## 🏗️ Architecture

```mermaid
flowchart TB
    subgraph Groups["WhatsApp groups"]
        MSG["Pharmacists and brokers<br/>posting offers and requests"]
    end

    subgraph Gateway["whatsclaw, a separate service"]
        SESSION["the shop's linked session"]
    end

    subgraph App["pharma-broker"]
        direction TB
        WH["POST /webhooks/whatsclaw<br/>HMAC-verified, stored, answered 202"]
        API["/api, session-cookie guarded<br/>messages • offers • requests • matches"]
        WORKER["queue:work<br/>reads posts, fetches media"]
        SWEEP["webhooks:sweep<br/>every minute"]
    end

    MODEL["OpenAI-compatible<br/>model endpoint"]
    DB[("PostgreSQL in the container<br/>SQLite on a dev box")]
    FILES[("storage/app/media")]
    UI["React SPA, frontend/"]

    MSG --> SESSION
    SESSION -->|signed delivery| WH
    WH --> DB
    SWEEP --> DB
    WORKER --> DB
    WORKER --> MODEL
    WORKER --> FILES
    API --> DB
    API --> FILES
    API -->|send a reply| SESSION
    UI -->|same-origin /api| API
```

| Part | Language | What it does |
| --- | --- | --- |
| `server/` | Rust, Laravel for Rust 0.4 | The session, the JSON API, the webhook inbox, the queue jobs, the model client, migrations |
| `frontend/` | TypeScript, React 19 | The screens: TanStack Router and Query, tables, forms, Tailwind 4 |
| `frontend/contract/` | TypeScript, zod | The single definition of every route and shape the app calls |
| whatsclaw | outside this repo | The WhatsApp gateway: one linked session per shop, signed deliveries in, sends out |
| PostgreSQL 17 | in the container | What ships |
| SQLite | on a dev box | What the tests and a laptop use, picked by the connection string |
| model | OpenAI-compatible | Reads a post into an offer or a request, and chooses which posts pair |

The browser never talks to whatsclaw. Media arrives through `/media/messages/{id}` from bytes this
application already holds, and the session key stays on the server.

---

## 📨 The life of one message

```mermaid
sequenceDiagram
    autonumber
    participant W as whatsclaw
    participant H as /webhooks/whatsclaw
    participant I as webhook_inbox
    participant Q as queue:work
    participant M as model
    participant D as database

    W->>H: delivery, signed
    H->>H: verify the HMAC
    alt signature missing or wrong
        H--xW: 401, nothing is stored
    else signature good
        H->>I: insert delivery_id (unique index)
        Note over I: a retry of the same delivery<br/>is answered "duplicate" and writes nothing
        H-->>W: 202 Accepted, the row is committed first
        H->>Q: claim the row, work off the request path
        Q->>D: participant, chat, message
        Q->>M: read the post
        M-->>Q: kind, name, strength
        Q->>D: message_reading
        alt the post was read
            Q->>D: offer or request
        else the read failed
            Q->>D: the reading with its error, the post stays unread
        end
        Q->>D: mark the delivery processed
    end
```

Three details in that diagram are worth their own sentence, because each one is a failure that has
already happened once:

- **The row is committed before the 202 goes out.** "Stored" has to mean committed, or the answer is a
  promise the process cannot keep.
- **The work starts after the answer.** whatsclaw fans one message out to several endpoints, and a slow
  answer from this one holds up every other endpoint on the session. A slow reading delays a message
  instead of losing it.
- **The delivery id is the dedupe.** It is stable across retries and replays of one delivery, and the
  unique index turns a retry into "duplicate" rather than a second post.

---

## ⚖️ Matching

```mermaid
flowchart LR
    subgraph In["open posts"]
        O["Offer"]
        R["Requests"]
    end
    C["candidate list<br/>nothing filtered by name first"]
    M["the model picks the pairs<br/>and says why in its own words"]
    P[("matches<br/>pending")]
    H{"a person decides"}
    OK["confirmed"]
    NO["rejected"]
    A[("audit_events<br/>who decided, and when")]

    O --> C
    R --> C
    C --> M
    M --> P
    P --> H
    H -->|confirm| OK
    H -->|reject| NO
    OK --> A
    NO --> A
```

Rust fetches the open posts and stores the answer; it does not decide. Nothing is filtered by name
first, because two people spelling one drug differently is exactly the pair that must not be lost.
Each suggestion carries the model's reason, so a reviewer reads why two posts belong together before
agreeing.

A match moves `pending` → `confirmed` or `rejected` once, by a person. The decision, the note and any
agreed price go on the row, and an audit event records who made it.

---

## 🛡️ What happens when something fails

```mermaid
stateDiagram-v2
    [*] --> stored: delivery signed and committed
    stored --> processing: a worker claims it
    processing --> processed: the work finished
    processing --> stored: it failed, fewer than 3 attempts
    processing --> failed: it failed 3 times
    processing --> stored: the claim expired and the sweep gave it back
    processed --> [*]
    failed --> [*]: a person reads the error
```

| Guard | What it protects against |
| --- | --- |
| HMAC on the webhook | Anything on the network posting a message into the shop's data |
| Unique `delivery_id` | A retry, a replay, or two workers taking one delivery |
| Claim with a 120 s timeout | A process that dies mid-delivery holding the row forever |
| `webhooks:sweep`, every minute | Rows whose worker died, given back without a person noticing |
| Three attempts, then `failed` | One unreadable post spending the sweep's day on itself |
| `schema:check` | A database built from a different tree than the binary in front of it |

`schema:check` is the one that is easy to skip and expensive to miss. `build.rs` hashes the names and
bytes of every migration source into the binary, the first run records that fingerprint, and every
later run compares. A mismatch exits non-zero and says to recreate the database. Migrations are edited
in place while the project is in development, so a persistent database that already exists would
otherwise keep the old schema and report success.

---

## 🚀 Running it

### On a dev box, SQLite and two processes

You need Rust 1.99+, Node 22+, and a model endpoint if you want posts read.

Three things have to be right before a single page renders, and each one used to fail by naming
something else:

- **Start the server from `server/`**, not from the repository root. Views and migrations are found
  relative to where it starts, so from the root every page answers 500 "the view `app` doesn't exist",
  which reads like a missing template rather than a wrong directory.
- **`APP_KEY` is 32 bytes**: either 32 characters, or `base64:` followed by base64 that decodes to 32.
  `cargo run -- key:generate` writes one in the right shape. It is not `ENCRYPTION_KEY`, which is the
  whatsclaw media key and does a different job.
- **Requests are answered only for the authority in `APP_URL`.** Any other `Host` - including one a
  proxy rewrote - gets a bare 400 with an empty body on every path except `/up`, which looks like a
  broken router rather than a refused host.

`serve` now checks the first two before it answers anything and says which one is wrong.

```sh
# The server
cd server
cp .env.example .env          # APP_KEY must be 32 bytes, DATABASE_URL picks the engine
cargo run -- migrate
cargo run -- db:seed demo     # 5 offers, 6 requests, 11 messages, for looking at the app
PHARMA_USER_PASSWORD='…' cargo run -- user:create --name "صيدلي" --email "you@example.test"
cargo run -- serve --host 127.0.0.1 --port 8000
```

```sh
# The app
cd frontend
(cd contract && npm ci)       # the oRPC contract's own dependencies
npm ci
npm run dev                   # http://localhost:3000, proxies /api, /login and /logout to :8000
```

`npm run build` produces the SPA in `frontend/dist`; `vite preview` serves it with the same three
proxies, which is how the screenshots above were taken.

The dev queue is `QUEUE_CONNECTION=database`, so readings wait for a worker:

```sh
cd server && cargo run -- queue:work
```

Without it the app accepts every delivery, stores it, and reads none, and every screen still looks
healthy. The container compose makes this mistake impossible by running the worker as its own service.

### In containers

```mermaid
flowchart TB
    BROWSER["browser"] -->|"127.0.0.1:8090"| WEB
    subgraph Host["the host"]
        direction TB
        WEB["web, nginx<br/>the only published port"]
        S["server<br/>pharma-broker serve"]
        WK["worker<br/>pharma-broker queue:work"]
        MIG["migrate, one shot<br/>migrate then schema:check"]
        P[("postgres:17<br/>pgdata volume")]
        MODEL["Docker Model Runner<br/>/engines/v1"]
    end
    WEB -->|"/api, /login, /media"| S
    MIG --> P
    S --> P
    WK --> P
    S --> MODEL
    WK --> MODEL
```

`docker-compose.yaml` is the file: `postgres`, a one-shot `migrate`, then `server` and
`worker` from the same image, then `web` as nginx and the only published port, on loopback
(`127.0.0.1:8090`). It is named `.rewrite` while the original tree's `docker-compose.yaml` is still in
the repository.

```sh
POSTGRES_PASSWORD='…' docker compose up -d --build
```

The model comes from Docker Model Runner on the host: the compose injects its endpoint into
`AI_BASE_URL` and its name into `AI_MODEL`, and sets `--reasoning-budget 0`. The path is `/engines/v1`,
not `/v1`; a wrong path looks exactly like a model that is down. Containers reach the host through
`host.docker.internal`.

If whatsclaw runs in a container on the same host, do not widen the port to `0.0.0.0`. Either put it on
this project's network and post to `http://web/webhooks/whatsclaw`, or publish on the bridge gateway
(`172.17.0.1:8090`). `AGENTS.md` has both, with what each one exposes.

---

## ⚙️ Configuration

The server reads its environment; nothing secret lives in the tree.

| Variable | Default | What it does |
| --- | --- | --- |
| `APP_KEY` | none, required | 32 bytes; `cargo run -- key:generate` writes one |
| `APP_URL` | `http://localhost:8000` | The URL the app sees, which decides the cookie's `Secure` flag |
| `DATABASE_URL` | `postgres://…` | `sqlite:///path?mode=rwc` picks SQLite; the string picks the engine |
| `SESSION_DRIVER` | `database` | Sessions in the database |
| `QUEUE_CONNECTION` | `database` | Readings and media fetch wait for `queue:work` |
| `WHATSCLAW_BASE_URL` | none, required | The gateway, e.g. `http://127.0.0.1:3000` |
| `WHATSCLAW_SESSION_KEY` | none, required | The session's API key. Server-side only; the browser never sees it |
| `WHATSCLAW_WEBHOOK_SECRET` | none, required | The secret deliveries to this endpoint are signed with. Ours alone |
| `WHATSCLAW_OPERATOR_JID` | empty | The pharmacist who receives match notifications |
| `WHATSCLAW_MEDIA_MAX_BYTES` | `8388608` | Bigger media is refused and recorded, never truncated |
| `WHATSCLAW_MEDIA_DIR` | `storage/app/media` | Where fetched media is written |
| `AI_BASE_URL` | unset | OpenAI-compatible endpoint. Unset means nothing is read |
| `AI_MODEL` | `qwen` | The model name sent with every call |
| `AI_API_KEY` | empty | Sent as a bearer token when set |
| `AI_PROMPT_VERSION` | `3` | Bumped when the prompt changes, so two readings are never confused |

With no `AI_BASE_URL`, the app still runs: messages arrive, are stored and listed, and the AI health
screen says no model is configured. That is the state the AI health screenshot above was taken in.

---

## 🔌 HTTP API

Every `/api` route is behind the session cookie. The contract in `frontend/contract/src/contract.ts`
is the same list as zod schemas, and `contract/src/check-against-server.ts` proves a running server
still matches them.

| Method | Route | What it does |
| --- | --- | --- |
| `GET` | `/api/session` | Who is signed in |
| `GET` | `/api/stats` | The dashboard's counts |
| `GET` | `/api/messages` | Stored posts, filtered and paged |
| `GET` | `/api/messages/{message}` | One post, with its reading and its items |
| `POST` | `/api/messages/text` | Send a message through the linked session |
| `POST` | `/api/messages/{message}/reparse` | Read one post again |
| `GET` | `/api/messages/failed` | Posts whose reading failed |
| `POST` | `/api/messages/bulk/reparse`, `/bulk/delete` | The same, for a selection |
| `GET` | `/api/offers`, `/api/requests` | The two sides of the market |
| `POST` | `/api/offers/{offer}/reclassify` | Move a post to the other side |
| `POST` | `/api/requests/{request}/reclassify` | The other direction |
| `GET` | `/api/matches` | Proposed pairs, filtered by status |
| `POST` | `/api/matches/run` | Ask the model for pairs among the open posts |
| `PATCH` | `/api/matches/{match}` | Confirm or reject one, with a note and an agreed price |
| `GET` | `/api/medications`, `/{id}/aliases` | Medications and the spellings they arrive as |
| `POST` | `/api/medications`, `/api/medications/aliases` | Add a medication or a spelling |
| `PATCH` | `/api/medications/{id}` | Rename a medication |
| `GET`/`POST`/`DELETE` | `/api/priority-medications` | The medications the shop watches first |
| `GET` | `/api/participants`, `/api/groups` | Who posts, and where |
| `GET` | `/api/audit-events` | Every decision, with who made it |
| `GET` | `/api/ai/health` | Whether posts are being read, and by what |
| `POST` | `/webhooks/whatsclaw` | Signed deliveries from the gateway. Not session-guarded; HMAC instead |
| `GET` | `/media/messages/{message}` | A post's media, from bytes this app holds |
| `GET` | `/up` | Health check |

---

## 🧪 Tests

```sh
cd server && cargo test        # 72 tests across the test binaries, green on this tree
cd frontend && npm test        # 75 tests in 14 files, green on this tree
cd frontend && npm run build   # vite build, then tsc over the app
```

The suite runs on SQLite, which is why the Postgres pass in `AGENTS.md` exists: one defect hid behind
that divergence (a duplicate check that only held where ids are assigned at commit under one writer),
and "it holds on both" is a belief until it is run on the second engine.

---

## 📁 Project layout

```
pharma-broker/
├── server/                       # the Rust application
│   ├── src/
│   │   ├── app.rs                # application configuration: migrations, auth, routes, middleware
│   │   ├── routes/               # web, api, webhooks
│   │   ├── http/handlers/        # one module per resource
│   │   ├── http/middleware/      # the HMAC check, Inertia
│   │   ├── jobs/                 # ParseMessage, FetchMedia
│   │   ├── services/             # the model readers, whatsclaw send and media, fingerprints
│   │   ├── actions/              # reading a post, session events
│   │   ├── models/               # one module per table
│   │   └── console/              # the commands: migrate, db:seed, user:create, schema:check
│   ├── database/migrations/      # edited in place, never added to
│   ├── database/seeders/         # demo data for looking at the app
│   ├── tests/                    # feature tests
│   └── build.rs                  # hashes the migrations into the binary
├── frontend/                     # the React app
│   ├── src/routes/               # one file per screen
│   ├── src/components/           # the screens' parts
│   ├── contract/src/             # the oRPC contract and its zod schemas
│   └── docs/screenshots/         # the captures in this README
├── docs/rewrite/                 # how this tree replaced the original one
├── docker-compose.yaml   # postgres, migrate, server, worker, web
└── AGENTS.md                     # the rules this code is written to
```

---

## 🗂️ The original tree

`bridge/` (Go, whatsmeow, gRPC client), `core/` (Rust, Axum, gRPC server, the 24-module matcher),
`proto/`, `docker-compose.yaml` and `Taskfile.yml` are the tree this application replaced. They are
still in the repository, they are not what runs, and they are not maintained: whatsclaw replaced the
bridge, and `server/` replaced the core. `docs/rewrite/` records what the replacement had to keep and
why. Nothing in this README describes that tree any more.

---

## 📄 License

MIT. See [server/LICENSE.md](server/LICENSE.md).

## 🙏 Acknowledgments

- [Laravel for Rust](https://github.com/laravel-rust/laravel-rust) for the application framework
- [whatsmeow](https://github.com/tulir/whatsmeow) for the WhatsApp protocol, through whatsclaw
- [TanStack](https://tanstack.com) for the router, the query layer and the tables
- [shadcn/ui](https://ui.shadcn.com) and [Radix](https://www.radix-ui.com) for the components
- The pharmacists of Giza who answered "what does this post actually mean"
