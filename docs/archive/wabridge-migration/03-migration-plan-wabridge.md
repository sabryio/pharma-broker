> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Migration Plan: gRPC → waBridge HTTP

> Analysis date: 2026-08-26 · Target: delete the Go bridge + entire gRPC layer (~10,700 LOC) and integrate the waBridge HTTP daemon (`http://localhost:7171`, `x-api-key` auth, JSON bodies)
> Companion docs: [01 Current Architecture](01-current-architecture.md) · [02 gRPC Inventory](02-grpc-usage-inventory.md) · [04 Code Quality](04-code-quality-findings.md) · [05 Roadmap](05-roadmap.md)

## Why this is a good trade (verified against the code)

| | Today (gRPC + Go bridge) | After (waBridge HTTP) |
|---|---|---|
| Codebase | ≈10,700 LOC across `bridge/`, `core/src/grpc`, `proto/` | 0 — daemon is external |
| Inbound transport | whatsmeow → chan → gRPC `ProcessMessage` with circuit breaker + retry buffer | signed webhook POST (or SSE stream) into axum |
| Outbound transport | tonic client → Go → whatsmeow, text only | reqwest `POST /v1/messages`, text **and** image/video/document |
| Pairing/QR ops | custom QR state machine + gin page on :5050 | waBridge console (external, already built) |
| Session status | invisible to core/frontend | events: `session.status`, `connected/disconnected/logged_out` |
| New deps in core | — | none: reqwest, hmac, sha2, axum all already in core/Cargo.toml:89-96,:129-140 |

The migration is *subtractive*: every capability waBridge replaces exists today as code that gets deleted. The only genuinely new code is one webhook receiver + one outbound HTTP client.

---

## Design decisions

### D1 · Inbound transport: webhook primary, SSE optional

**Recommendation: HMAC-signed webhook as the production path; SSE consumer as an opt-in dev/fallback mode** (`WABRIDGE_USE_SSE=true`).

Facts driving this:

- Webhook deliveries are recorded in waBridge history with manual replay — that is the recovery mechanism when core restarts (deliveries time out at 10s and are *not* auto-retried).
- The current ingestion handler already acks before AI work: `ProcessMessage` returns after the raw_messages insert; parsing runs in a spawned task (`core/src/grpc/server.rs:301-328` vs `:372-449`). The 10-second webhook timeout fits the existing fast-path shape — **keep ingestion synchronous-and-quick, keep AI parse spawned**.
- Signature verification needs `hmac` + `sha2` — already direct dependencies (core/Cargo.toml:130-131); precedent code exists at core/src/ws/auth.rs:137-190.
- Topology supports it both ways: host waBridge → dockerized core via published port `8082:8081` (docker-compose.yaml:61); dockerized core → host waBridge via `host.docker.internal` which is **already mapped** (`extra_hosts: host.docker.internal:host-gateway`, docker-compose.yaml:74-75).
- SSE (`GET /v1/events`) is a nice dev mode: no webhook registration, no secret handling, covers session-lifecycle types; but it has no delivery history, so a disconnected consumer silently loses events.

Both consumers should normalize into one internal event enum so the choice stays swappable.

### D2 · Extract the ingestion pipeline FIRST (critical enabler)

~640 lines of business logic live inline in the tonic handler `process_message` (`core/src/grpc/server.rs:172-807`): group auto-create, participant upsert, raw-message persistence, AI-parse spawn, retry-queue enqueue, priority scoring, confidence gating, offer/request creation with dedup, match-queue enqueue, WS broadcasts, audit logs.

**Step 0 of the migration is a pure refactor**: move this into `core/src/ingest/` (e.g., `IngestService` + dependencies struct, mirroring what `GrpcRepositories`/`params.rs` already assemble). The tonic handler becomes a thin caller; then the webhook handler becomes another thin caller of the same service. Do not attempt to write the webhook receiver against logic still trapped in server.rs.

Note there are already two parallel ingestion entries (inline spawn vs BatchProcessor/UnprocessedPoller over `raw_messages.get_unprocessed`, main.rs:232-297). Extraction should unify them on the same service.

### D3 · Event payload mapping (webhook → domain)

What the pipeline actually consumes (verified field-by-field):

| Domain need (from proto RawMessage) | Source in waBridge event | Notes |
|---|---|---|
| stable message id → `raw_messages.id` PK | `message.received` id | **Must be WhatsApp-native & stable** — DB-level dedup (server.rs:306-318, duplicate-key tolerated) dies without it |
| `group_jid` | chat/group JID | gate on `groups.monitoring` happens in core anyway (server.rs:232-242) |
| `sender_jid`, `sender_phone` | sender JID (+LID→phone if provided) | participant lookup key |
| `sender_name` | push name if present | feeds AI parse context |
| `content` | body text | RAG + AI input |
| `timestamp` | event timestamp | confirm format (unix secs vs ISO8601) |
| `reply_to_id/content/sender` | reply context if present | **inert today** — the Go bridge never populated them (client.go:78-88 sets nothing; domain.Message has no such fields). waBridge could make them real for the first time, improving AI parse context (retry_processor.rs:138 already consumes them) |
| from_me filter | `from_me` flag | must move into the core receiver (bridge did it at bridge/app/bridge.go:169-176) |
| trace id | generate in receiver (or accept header) | old `x-request-id` metadata contract disappears |

### D4 · Outbound client

New `core/src/wabridge/` (reqwest) implementing the existing send semantics:

```rust
POST {WABRIDGE_BASE_URL}/v1/messages
x-api-key: <key>
{ "type": "text", "to_jid": "<num>@s.whatsapp.net", "body": "..." }
```

- Keep the REST contract `POST /api/messages/send` byte-compatible — frontend/src/api/messaging.ts:32-40 and validation/audit tests (messaging.rs:270-483) survive untouched.
- Keep `MAX_CONTENT_LENGTH = 4096` validation (messaging.rs:17) until confirmed against waBridge limits.
- Map timeouts/network errors onto the existing `FailureReason` taxonomy (NetworkError/Timeout variants already exist). **Improvement now possible**: write failed sends into `retry_queue_items` — today outbound failures never retry (messaging.rs:216-257), the machinery just never consumed them.
- `reference_id` (proto SendMessageRequest:135) maps naturally to waBridge's returned message `id` correlation.
- Media (image/video/document + `/v1/media/upload`, 2h expiry on refs) is new capability — phase 4, not required for parity.

### D5 · Group lifecycle gap ⚠️

- `GetMonitoredGroups` pull: trivially replaced — core reads its own `groups.monitoring` column (crates/db/src/repo/group.rs:41-94); the bridge-side cache was only an optimization.
- `SyncGroups` push: **no documented waBridge equivalent** (docs mention only per-message info + `contacts/check`). Consequence: groups auto-created from messages will have `name = JID` (already true today, client.go:235), `member_count = 0`, and no bulk participant enrichment (per-message participant linking still works, server.rs:244-295). Options:
  1. Accept degradation (recommended first step — display names were already JIDs),
  2. Check whether waBridge exposes group listing beyond the documented routes,
  3. Extend waBridge with `GET /v1/groups` (it's your daemon).

### D6 · ConnectMatch fate

One caller total: the offline `pharma-analysis auto-confirm --execute` CLI (main.rs:34,:721,:732). The live system never calls it. Decision needed:
- **Retarget** CLI to `POST /v1/messages` (intro text works; VCard contact cards have no waBridge equivalent type — would degrade to text with phone numbers), or
- **Drop** the dormant operator-notification flow entirely.

### D7 · Session lifecycle & operator UX

Pairing moves to the waBridge console (create session → start → scan QR). What's worth rebuilding in core/frontend:

- Consume `session.status` / `session.qr` webhooks or SSE `connected/disconnected/logged_out/qr_codes_exhausted`
- Broadcast a new `WsEvent::SessionStatus` on the existing broadcast channel(100) (ws/mod.rs:51-107) → dashboard badge
- Optional `GET /api/whatsapp-status` health endpoint proxying last-known state
- Replaces: bridge QR page (:5050), `/qr/ws`, startup HealthCheck ping — all deleted with the bridge

### D8 · Configuration (one canonical set)

Retire `BRIDGE_GRPC_CORE_ADDR` / `BRIDGE_GRPC_ADDR` / `BRIDGE_GRPC_URL` / `GRPC_PORT` (three competing names for one address today — inventory §5). Introduce:

| Variable | Example | Purpose |
|---|---|---|
| `WABRIDGE_BASE_URL` | `http://localhost:7171` (compose: `http://host.docker.internal:7171`) | daemon base |
| `WABRIDGE_API_KEY` | (secret) | session-scoped `x-api-key` |
| `WABRIDGE_SESSION` | `pharma-main` | session id/name for webhook registration & SSE (redundant-but-explicit if key is session-scoped) |
| `WABRIDGE_WEBHOOK_SECRET` | (secret) | HMAC-SHA256 verification |
| `WABRIDGE_WEBHOOK_URL` | `http://localhost:8082/api/webhooks/wabridge` | registered on the session |
| `WABRIDGE_USE_SSE` | `false` | dev/fallback inbound mode |

Precedent for secret-shaped env vars exists (`WS_SECRET`, ws/auth.rs:30). Root `.env.example` (entirely bridge-scoped) gets rewritten; `bridge/config.yml` and its ~35 viper keys die with the bridge.

### D9 · Security notes

- Verify `X-Webhook-Signature` as hex HMAC-SHA256 **over the raw body bytes**, constant-time compare, before parsing; dispatch on `X-Event-Type`. Reject bad signatures with 401 and log (don't leak) the mismatch.
- The endpoint is machine-to-machine: exclude it from JWT/CORS assumptions; localhost-only trust holds only while waBridge isn't exposed beyond the host.
- `WABRIDGE_API_KEY` shown once at mint — store in env/secret manager, never log.
- Optional hardening: reject webhooks whose embedded timestamp drifts > N minutes (replay protection) — cheap since signature covers the body containing the timestamp.

---

## Phased implementation

### Phase 0 — Prep (pure refactor, no behavior change) · ~2–3d
- [ ] Extract ingestion pipeline from `grpc/server.rs:172-807` into `core/src/ingest/`; tonic handler becomes thin caller
- [ ] Introduce `MessageSender` trait; current impl wraps `BridgeClient`; retarget `api/messaging.rs` to the trait
- [ ] Full test suite green (`task core:test`, clippy)

### Phase 1 — Inbound cutover · ~2–3d
- [ ] Add `POST /api/webhooks/wabridge` to `create_router` (routes.rs:99-597): raw-body HMAC verify → normalize event → `IngestService`
- [ ] Unit tests: signature verification (valid/tampered/wrong-secret), event mapping table tests
- [ ] Use the waBridge console webhook preview/simulated deliveries to validate before live traffic
- [ ] Register webhook on session; stop gRPC source; remove `start_grpc_server` from main.rs tokio::select (main.rs:482-514)
- [ ] Optional SSE consumer module behind `WABRIDGE_USE_SSE`

### Phase 2 — Outbound cutover · ~1–2d
- [ ] Implement `MessageSender` for waBridge HTTP client (text); switch impl
- [ ] Retarget or drop pharma-analysis ConnectMatch (D6)
- [ ] Delete `core/src/grpc/bridge_client.rs`

### Phase 3 — Removal & cleanup · ~1–2d
- [ ] Delete `core/src/grpc/` (1,244 LOC), `core/build.rs`, `proto/`, tonic/prost deps (Cargo.toml:93-96,:182-183)
- [ ] main.rs: drop grpc imports/env/service wiring (~90 lines)
- [ ] api/routes.rs: drop `bridge_client` state (:24,:60,:92); messaging.rs error variant `GrpcError` → `UpstreamError`
- [ ] metrics/mod.rs:79-82 gauge + Grafana panel pharma-broker.json:534,:539
- [ ] Dockerfile: protobuf-compiler (:13), COPY proto (:21), EXPOSE 50051 (:56); compose: bridge service (:91-114), ports :57-62,:105, env :59,:99; root .env.example rewrite; Taskfile bridge tasks (:144-164,:248-251,:295-318)
- [ ] Docs: Readme.md ×2, docs/architecture/00-system-overview.md, docs/phases/01-message-ingestion.md, stale `002-grpc-communication.md` references

### Phase 4 — Capabilities unlocked (optional, post-migration)
- [ ] Media messages end-to-end (`/v1/media/upload` → message with `media_ref`)
- [ ] Populate `reply_to_*` from incoming payloads → richer AI parse context (first time ever non-null)
- [ ] Send-failure entries into retry queue with backoff
- [ ] Session-status surfacing to frontend (WsEvent + badge)
- [ ] Prometheus target for host waBridge (needs `host.docker.internal` scrape config addition)

**Total parity migration estimate: ~6–10 working days**, dominated by the Phase 0 extraction.

---

## Risks & mitigations

| # | Risk | Severity | Mitigation |
|---|---|---|---|
| R1 | Webhooks aren't auto-retried; core downtime loses events | High | waBridge history + manual replay runbook; optional SSE reconciliation sweep on startup; alert on missed-heartbeat |
| R2 | Message IDs unstable → dedup breaks → duplicate offers/requests | High | Confirm ID stability before cutover; semantic dedup (≤10min, ≥0.95 embedding, server.rs:577-607) is a second net but shouldn't be load-bearing |
| R3 | Group metadata degradation (names/members/participants) | Medium | D5 options; verify what waBridge actually offers |
| R4 | 10s webhook timeout vs slow ingestion | Medium | Keep ack-before-AI shape; move any slow step out of the request path |
| R5 | API key scoped to one session | Low | Single-session deployment today; multi-session later = multiple keys/webhooks |
| R6 | Contact cards unsupported (ConnectMatch UX loss) | Low | Dormant flow anyway (D6); degrade to text or drop |
| R7 | Payload schema unknowns (timestamp format, reply context, push names) | Medium | Console webhook preview fires simulated payloads; build normalizer tolerant to missing fields, map-test each |
| R8 | Localhost trust assumption | Medium | Signature verification mandatory regardless; revisit TLS/binding if topology changes |

## Open questions (need answers before/during Phase 1)

1. Exact `message.received` payload schema? (console preview can dump one)
2. Does waBridge expose any group-listing/participants API beyond `contacts/check`?
3. Will waBridge run on the host or join the compose network? (affects `WABRIDGE_BASE_URL` / webhook URL values only)
4. Timestamps: unix seconds or ISO8601?
5. Keep `pharma-analysis auto-confirm` flow (retarget to HTTP) or retire it?
