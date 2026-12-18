> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Code Quality Findings

> Analysis date: 2026-08-26 · Scope: whole `core/` workspace (111,402 LOC Rust) + `bridge/` (8,891 LOC Go), weighted toward the messaging stack
> Companion docs: [01 Current Architecture](01-current-architecture.md) · [02 gRPC Inventory](02-grpc-usage-inventory.md) · [03 Migration Plan](03-migration-plan-wabridge.md) · [05 Roadmap](05-roadmap.md)

## Size & removal math

| Tree | Files | LOC |
|---|---|---|
| core/src/** | 176 | 67,348 (incl. ~16,300 inline test lines) |
| core/tests/** | 23 | 16,484 |
| crates/db | 86 | 14,750 |
| crates/agentjson | 20 | 8,167 |
| crates/pharma-analysis | 10 | 3,574 |
| crates/ai-client | 8 | 1,079 |
| bridge/**/*.go | 40 | 8,891 |

Deleting gRPC + bridge removes ≈10,300 LOC (8.6%). Follow-on dead modules (§2) add ~4,900 (~4%) → **~12–13% total reduction** without touching business logic.

---

## P0 — Fix before or during migration

### ⚠️ The ingestion pipeline exists 4 times, divergent (D1)

The "AI parse → embed → dedup → build Offer/Request → save → WS event → audit" flow is implemented four ways:

| Copy | Location | ~LOC | Unique drift |
|---|---|---|---|
| gRPC live path | core/src/grpc/server.rs:347-800 (spawned task) | ~450 | only copy with duplicate-detection + medication-resolver + priority |
| BatchProcessor | core/src/parsing/processor.rs:210-529 | ~320 | only copy with multi-pass retry; emits **no metrics**; hard-codes resolver to None |
| Single reprocess | core/src/api/raw_messages.rs:451-776 | ~325 | skips normalization before embedding (raw_messages.rs:592 vs server.rs:483) |
| Bulk reprocess | core/src/api/raw_messages.rs:1062-1347 | ~285 | same |

Also disagrees on RAG depth: `find_relevant(..., 5)` at server.rs:374 vs `find_relevant(..., 3)` at processor.rs:177.

**Fix:** extract one `IngestionService::ingest(msg_id, content, ctx)` — this is *also* migration Phase 0 (doc 03, D2). Saves ~800–1,000 LOC and ends behavioral drift. Effort M.

### ⚠️ RetryProcessor discards its results (functional bug)

core/src/worker/retry_processor.rs:129-131 — *"For now, we'll just try AI parsing again…"* — the retried parse result is discarded (`Ok(_result)` at :143). **Retried messages never produce offers/requests.** The retry dashboard shows recovery that doesn't happen.

### ⚠️ No auth is actually enforced

Two auth systems exist, neither wired into the router:
- JWT middleware (api/middleware/jwt.rs, 438 LOC): never layered; sole reference a feature-gated test (tests/phase09_security.rs:12)
- Hand-rolled HMAC WS token (ws/auth.rs:117-140+): used only for `/ws`
Meanwhile REST routes sit behind `CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any)` (routes.rs:591-596). Decide the story (JWT recommended — dep already present), then wire it. Effort S/M. Security-relevant regardless of the WhatsApp transport swap.

### ⚠️ Metrics die silently with gRPC unless rewired

These metrics' **only** callers are inside grpc/server.rs: `record_message_received` (:331), `record_offer_created` (:621), `record_request_created` (:704), `record_ai_parse` ×4 (:399,:403,:433,:741). Deleting server.rs without re-emitting from the extracted IngestionService turns Grafana panels dark (messages received, offers/requests created, AI parse totals/durations). Add explicit metric emission to the Phase 0 extraction checklist. Also: 11 more metrics functions have zero callers at all — sweep while there (metrics/mod.rs, §Dead K13).

---

## Duplication patterns

| # | Pattern | Files | Dup LOC | Evidence | Fix | Pri |
|---|---|---|---|---|---|---|
| D2 | Exact+semantic duplicate-check block ×6 | grpc/server.rs:573-611,:655-693; api/raw_messages.rs:630-660,:690-720,:1218-1248,:1279-1309 | ~170 | `find_recent_duplicate` called 6× with identical ~35-line bodies | generic `check_item_duplicate<T>` helper (~50 LOC) | P0 |
| D3 | Offer/Request struct literals ×8 | server.rs:553,:635; processor.rs:442,:486; raw_messages.rs ×4 | ~100 | processor copy forgets master_medication_id | constructors `Offer::from_parsed(...)` | P1 |
| D4 | Urgency conversion duplicated despite canonical impl | ai/pharma_types.rs:71 canonical vs server.rs:147-154 + raw_messages.rs:1512-1519 copies | 16 | byte-identical hand copies | call `.to_db_urgency()` | P1 |
| D6 | Med-name normalization ×7 | matching/blocklist.rs:153 == safety_guardrails.rs:407 == hard_negative.rs:231 (byte-identical); ensemble.rs:336; priority/detector.rs:180; bin/seed_medications.rs:323; **cross-crate**: db/repo/medication_alias.rs:153 vs matching/arabic.rs:157 (two Arabic-normalization truths — DB aliases and matcher keys can disagree) | ~90 | identical 7-line bodies cited in audit | one `normalization` module in pharma-db shared by both crates | P1 |
| D7 | API error-mapping boilerplate ×93 sites across 12 files | curation.rs ×14, match_reviews.rs ×23, participants ×8, priority_medications ×9, … | ~150 | `.map_err(\|e\| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))` everywhere (curation.rs:142 sample) | `ApiResult<T>` + `From<db::Error>` → sites become `?` | P2 |
| D8 | 34 hand-rolled `fn from_env()` config loaders | circuit_breaker.rs, jwt.rs, abtest.rs, auto_approve.rs, janitor.rs, ws/auth.rs, pharma_parser.rs, … | ~500 | same env-parse-default dance; `config = "0.15.19"` sits unused in Cargo.toml | one typed `Settings::load()` via the already-present `config` crate | P1 |
| D9 | Worker-loop scaffolding ×5 + 5 drain blocks in main.rs | match_processor.rs:62, auto_approve_worker.rs:61, unprocessed_poller.rs:103, retry_processor.rs:46, janitor.rs:138; main.rs:533-576 | ~200 | same tokio::select! skeleton | generic WorkerLoop helper | P2 |
| D11 | Test proptest strategies duplicated per suite | arabic_matching_properties.rs:26-130 vs engine_integration_properties.rs:22-87; auto_approve_properties.rs:29-60 | ~150 | same Arabic-string generators rewritten | shared tests/common/mod.rs | P2 |

(D5 — JID validation ported Go↔Rust verbatim — resolves itself when bridge/ dies.)

## Dead code (verified zero references across src/tests/frontend/bins)

| # | Item | Location | LOC | Pri |
|---|---|---|---|---|
| K1 | `retry` module — incl. `RetryConfig::for_grpc()` with no caller | core/src/retry/mod.rs | 353 | P1 |
| K2 | `queue::MessageQueue` framework — production queues are DB tables + mpsc | core/src/queue/mod.rs | 339 | P1 |
| K3 | `config.rs` stub ("TODO: Port from legacy/pkg/config/config.go"), zero imports | core/src/config.rs | 36 | P2 |
| K4 | Entire db service layer (10 services), exported but never constructed | crates/db/src/service/* | 1,479 | P1 |
| K5 | Mock/integration test harness; feature never enabled anywhere | crates/db/src/testing.rs + cfg blocks | 360 | P2 |
| K6 | Email + Telegram notifiers — engine hard-wires NullNotifier, `set_notifier` never called | notify/email.rs (305), telegram.rs (248) | ~600 | P1 |
| K7 | Pipeline WebSocket endpoints implemented but **never mounted** in router (frontend hooks call them!) | ws/pipeline.rs; routes.rs:588 mounts only `/ws`; frontend/src/hooks/use-pipeline-websocket.ts:534-545 | 393 | P1 |
| K8 | JWT middleware unwired | api/middleware/jwt.rs | 438 | P0 (see above) |
| K9 | Rate limiter never installed as middleware | api/rate_limit.rs | 368 | P1 |
| K10-K12 | MatchingService stub, unused domain types, `_medication_similarity_weighted` | matching/service.rs; domain/types.rs; fuzzy.rs:361 | ~190 | P2 |
| K13 | 11 of 22 metrics functions zero-called — incl. gauge `pharma_active_grpc_connections` nothing sets | metrics/mod.rs | ~80 | P2 |

Becomes dead the moment gRPC dies: `proto_to_domain` + `convert_urgency_level` glue (server.rs:118-154), GetStats/HealthCheck/GetMonitoredGroups/SyncGroups handlers, BridgeClient, proto-only metric callers (see P0 warning), build.rs, tonic deps, pharma-analysis's bridge import (main.rs:34 — breaks compile until retargeted).

Not dead, just latent: agentjson (8,167 LOC crate, external surface exercised = one function `json_prob_parser::parse` at ai-client/client.rs:274) — keep, it earns its keep repairing truncated LLM JSON.

## Redundancies

| # | Concern | Implementations | Verdict | Pri |
|---|---|---|---|---|
| R1 | Retry/backoff ×5 | dead retry/mod.rs; ai-client loop (client.rs:247-347); poller backoff w/ `[retry:N]` markers **written by nobody** (unprocessed_poller.rs:140-181,:226); DB retry_queue + worker whose failure reasons come from substring-matching error text (server.rs:407-420); bin hand loop | Four live mechanisms with different semantics; poller and DB queue can fight over the same message | P0 |
| R2 | Circuit breaker / rate limiter in both languages | core ai/circuit_breaker.rs (500) + unwired rate_limit.rs vs bridge resilience/* (dies) | Keep core AI breaker; wire or delete limiter | P1 |
| R3 | Config ×3 | stub config.rs + 34 from_env()s + parsing/config.rs (+ viper, dies) | consolidate via `config` crate | P1 |
| R4 | Message representation ×3 per hop | Go Message struct → proto RawMessage → entity, two converters | collapses to daemon-JSON → entity after migration | P1 |
| R5 | Dual identity vocabulary for DB models | repository re-exports same models as `Offer` *and* `traits::OfferModel`; ID newtypes adopted at 1 site each | pick one vocabulary | P2 |
| R6 | Health/stats ×3 | gRPC HealthCheck/GetStats + HTTP /health*,/api/stats + bridge gin health | keep HTTP only | P2 |
| R8 | reqwest double major | core 0.13.1 vs ai-client 0.12.26 — two hyper stacks in one binary | align to 0.13 | P2 |

## Library opportunities

Already in Cargo.toml and relevant: hmac+sha2+hex, jsonwebtoken 9, **config 0.15 (unused)**, reqwest, strsim, metrics-rs, axum/tower.

| # | Hand-rolled today | Recommended | Effort | Saved | Notes |
|---|---|---|---|---|---|
| L1 | 3 retry implementations (plus dead module) | `backoff 0.4` for ai-client; delete retry/mod.rs | S | ~180 active + 353 dead | keep ai-client's repair-aware predicate as `is_retryable` |
| L2 | Token-bucket limiter (unwired, 368 LOC) | `governor 0.10` / tower-governor — and actually mount it | S | ~330 | also closes K9 |
| L3 | TTL caches without eviction (priority/detector.rs:24-160; embedding_cache grows unbounded — skips but never evicts expired entries) | `moka 0.12` or a 30-line expiry sweep | M | ~120 + correctness | unbounded growth is the real issue |
| L4 | 34 from_env() loaders + unused dep | adopt `config` crate (already present) OR drop the dep | M | ~400 | stage per subsystem |
| L5 | Custom HMAC token scheme + parallel JWT system | standardize on jsonwebtoken (present); wire one middleware or consciously go open | S | ~250 | closes R7/K8 |
| L6 | dual reqwest majors | bump ai-client to 0.13 | S | compile time | none |
| L7 | lazy_static ×3 | std LazyLock | S | −1 dep | MSRV ≥1.80 |

Explicitly **not** recommended for replacement: agentjson, strsim/fuzzy heuristics (encode pharmacy-specific rules), metrics-rs aggregation.

---

## Priority summary

- **P0**: unify ingestion pipeline (D1) — doubles as migration Phase 0 · fix RetryProcessor result-discarding · decide+wire auth (R7/K8) · plan metrics rewiring before deleting gRPC · rationalize retry mechanisms (R1)
- **P1**: delete ~4,900 LOC dead modules (K1,K2,K4,K6,K7,K9) · unify normalization (D6) + dup-check helper (D2) + Offer/Request constructors (D3,D4) · config consolidation (L4/D8)
- **P2**: ApiResult helper (D7) · WorkerLoop scaffold (D9) · vocabulary unification (R5) · reqwest/LazyLock/test-commons sweeps
