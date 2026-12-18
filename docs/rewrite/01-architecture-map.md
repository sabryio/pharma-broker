> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# PharmaBroker: what the system is today

Read from the repo at `faae73c` (public `sabryio/pharma-broker`), 679 tracked files.
Line counts below exclude generated code (`bridge/proto/pharma.pb.go`).

| Area | Lines | What it is |
| --- | --- | --- |
| `bridge/` | 7,289 Go | WhatsApp client + gRPC edge |
| `core/src/` | 67,348 Rust | Axum REST, gRPC server, matching, AI parsing, workers, WS |
| `core/crates/` | 27,694 Rust | `db`, `pharma-analysis`, `ai-client`, `agentjson` |
| `frontend/src/` | 45,468 TS/TSX | React 19 dashboard |
| `proto/` | 143 | the gRPC contract between the two |
| `docs/`, `analysis/`, `future/` | 11,638 md | design docs, roadmaps, analysis |

## The pipeline, end to end

```
WhatsApp groups
   │  whatsmeow (Go), session store = SQLite file
   ▼
bridge/  :5050 HTTP (health + QR), :50052 gRPC (PharmaBridge)
   │  dedupe → rate limit → 20 workers
   │  gRPC ProcessMessage
   ▼
core/  :8081 REST, :50051 gRPC (PharmaCore), WS
   │  raw_messages → AI parse → offers/requests → matching → review_queue
   │  workers: match_processor, auto_approve, janitor, retry_processor, unprocessed_poller
   ▼
PostgreSQL 18 (pgvector + BM25)  ←→  React 19 dashboard (axios REST + WS)
```

Outbound runs the other way: the dashboard calls `POST /api/messages/send` on core, core calls
`BridgeClient.SendMessage` over gRPC, the bridge sends through whatsmeow. `ConnectMatch` makes the
bridge send the operator an intro plus two contact cards.

## bridge/ (Go, hexagonal)

Ports in `bridge/ports/`, adapters around them, wired with uber/fx in `bridge/cmd/bridge/main.go`.

- `adapters/whatsapp` — whatsmeow client: session in SQLite (`store_path`), QR pairing with terminal
  render and retries, event handler for messages, group list, history sync events.
- `app/bridge.go` — orchestration: source → dedupe → rate limiter → worker pool → gRPC sink; group
  sync every 5 minutes both ways (`GetMonitoredGroups` from core, `SyncGroups` to core).
- `deduplicator/` — in-memory LRU, 10 s window, 10k entries, 30 s TTL.
- `resilience/` — rate limiter 1000/min (burst 100), circuit breaker 3 failures / 30 s, retry buffer
  of 1000, exponential-backoff reconnector (5 s → 5 min, infinite).
- `historysync/` — cooldown 5 min, max age 24 h, max 1000 messages per sync, its own dedupe cache.
- `adapters/grpc` — gRPC server (SendMessage, ConnectMatch) and the client to core.
- `qr/` — pairing state machine, HTTP + WebSocket endpoint, PNG generation.
- `cache/group_cache.go`, `infra/config` (YAML + `BRIDGE_*` env), `infra/http` (gin health server).

Nothing in the bridge knows about pharmacy: it is a WhatsApp transport with resilience.

## core/ (Rust)

Entry point `core/src/main.rs`: SeaORM connection, migrations, AI parser, matching engine, 11 repos,
Axum router, tonic gRPC server, WS broadcast, workers.

- `api/` — 26 route modules (`routes.rs` is the map): offers, requests, matches, match reviews,
  review queue, curation, weights, participants, raw messages, reparse, reclassify, groups,
  priority medications, analytics, audit trail, audit records, diagnostics, calibration,
  confidence, uncertainty, embedding cache, pipeline visualization, supervision, AI health,
  messaging (send), plus `/health*` and `/metrics`.
- `grpc/` — `PharmaCore` service (ProcessMessage, GetStats, HealthCheck, GetMonitoredGroups,
  SyncGroups) and `BridgeClient` (SendMessage, ConnectMatch).
- `ai/` — `PharmaParser` (prompt building, token batching, circuit breaker, feedback loop) over the
  `ai-client` crate; local models through Docker Model Runner (Qwen, Ministral, Gemma).
- `matching/` — ~45 modules: Arabic normalisation, fuzzy, embeddings, FTS/BM25, concentration and
  form parsing, pharmaceutical validator, ensemble, hierarchical matcher, hard negatives,
  calibration (Platt), uncertainty, thresholds, weights learner, warm start, safety guardrails,
  auto-approve, A/B, persistent audit, scheduler.
- `worker/` — match processor, auto-approve, janitor, retry processor, unprocessed poller.
- `ws/` — broadcast of offer/request/match events, HMAC or JWT auth, pipeline viewer stream.
- `notify/` — Telegram and email operator notifications.
- `domain/`, `repository/`, `priority/`, `parsing/`, `queue/`, `retry/`, `metrics/`, `config.rs`.

Crates: `db` (SeaORM entities, repos, services, 20 migrations: groups, raw_messages, offers,
requests, matches, match_queue, review_queue, audit_logs, feedback_records, weight_history,
participants, medication_master, medication_aliases, match_audit_records, auto_approve_config,
supervision_audit_log, medication_pair_cooldowns, bm25 indexes, retry_queue, priority_medications);
`pharma-analysis` (health, quality, timeseries, integrity, stale, business); `ai-client`;
`agentjson` (JSON extraction and repair).

## frontend/ (React 19)

Vite 7, TanStack Router/Query/Table, shadcn/radix + Tailwind 4, axios client in `src/api/`
(14 modules), Redux store, 13 routes: dashboard, offers, requests, matches, review queue, parsing
review, raw messages, groups, priority medications, supervision, debug recordings, ai health.
No shared contract with the server: types are hand-written per API module.

## Infrastructure

`docker-compose.yaml`: postgres (custom image with pgvector + pg_textsearch), core, bridge,
frontend, prometheus, grafana, and four Docker Model Runner models. `Taskfile.yml` wraps every
build/test/dev task. Root `package.json` + `drizzle.config.ts` exist only for `drizzle-kit studio`
against the same database. `proto/pharma.proto` defines `PharmaCore` (5 RPCs) and `PharmaBridge`
(2 RPCs) with 12 messages.

## What dies when the bridge goes

Deleted outright:

- all of `bridge/` (7.3k lines), including whatsmeow, the session SQLite file, QR pairing, group
  cache, history-sync handler, dedupe, rate limiter, circuit breaker, retry buffer, reconnector;
- `proto/pharma.proto`, `bridge/proto/pharma.pb.go`, `bridge/proto/pharma_grpc.pb.go`;
- `core/src/grpc/` (server and `BridgeClient`), and the gRPC deps in `core/Cargo.toml`;
- `POST /api/messages/send`'s path through `BridgeClient`;
- the `bridge` service and `bridge_data` volume in docker-compose, the bridge tasks in `Taskfile.yml`.

Re-implemented against whatsclaw rather than deleted (the behaviour is still needed):

- session/pairing status → whatsclaw owns pairing; we only need to know which session is linked;
- group discovery and group filtering → was `GetJoinedGroups` + `SyncGroups`;
- history/backfill → was the history-sync handler;
- inbound dedupe → was the LRU; must become persistent because webhooks retry;
- outbound send, operator alerts, contact cards → was `SendMessage`/`ConnectMatch`;
- reconnect/silence detection → was the reconnector plus health endpoints.

Untouched by the bridge going away: the database schema, AI parsing, matching, review queue,
stats, audit, priority detector, notifications, and the whole frontend.
