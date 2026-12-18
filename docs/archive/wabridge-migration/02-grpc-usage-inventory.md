> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# gRPC Usage Inventory

> Analysis date: 2026-08-26 · Scope: every file, call site, port, and config key touched by gRPC (`tonic`/`prost`/Go `grpc`) across the repo.
> Companion docs: [01 Current Architecture](01-current-architecture.md) · [03 Migration Plan](03-migration-plan-wabridge.md) · [04 Code Quality](04-code-quality-findings.md) · [05 Roadmap](05-roadmap.md)

## TL;DR

- The proto contract is a single file: `proto/pharma.proto` (143 lines), defining `PharmaCore` (bridge→core) and `PharmaBridge` (core→bridge).
- **~10,700 LOC die outright** when the gRPC layer + Go bridge are removed: 1,244 LOC in `core/src/grpc`, 143 LOC proto, ≈9,300 LOC in `bridge/`.
- **The single outbound messaging path** is: frontend → REST `/api/messages/send` → axum → tonic `BridgeClient` → Go `SendMessage`.
- Several RPCs are already dead weight: `GetStats` has **zero callers**, and `ConnectMatch` is called only by an offline CLI tool.
- Frontend has **zero gRPC awareness** — the swap is invisible to it as long as `/api/messages/send` semantics survive.

---

## 1. Proto contract

`proto/pharma.proto` is the only `.proto` file in the repo.

| Service | Direction | RPCs |
|---|---|---|
| `PharmaCore` | bridge → core | `ProcessMessage`, `GetStats`, `HealthCheck`, `GetMonitoredGroups`, `SyncGroups` (proto/pharma.proto:8) |
| `PharmaBridge` | core → bridge | `ConnectMatch`, `SendMessage` (proto/pharma.proto:26) |

Generated code locations:

- **Go**: checked into git — `bridge/proto/pharma.pb.go` (1,167 lines) and `bridge/proto/pharma_grpc.pb.go` (435 lines); regenerated via `go generate` (bridge/proto/generate.go:3).
- **Rust**: not checked in — `tonic_prost_build` writes to cargo OUT_DIR (`target/<profile>/build/pharma-core-<hash>/out/pharma.rs`), included via `tonic::include_proto!("pharma")` (core/src/grpc/mod.rs:11). Codegen driven from `core/build.rs:14-17`.

---

## 2. Rust-side files

| File | Role | Fate when gRPC removed |
|---|---|---|
| `core/build.rs` (22 LOC) | Compiles proto via `tonic_prost_build::configure()`; resolves proto at `../proto` (dev) or `./proto` (Docker) (:8-12) | **Delete** — sole purpose is proto compilation |
| `core/src/grpc/mod.rs` (16 LOC) | Module root, `include_proto!`, re-exports BridgeClient/params/server (:11,:14-16) | **Delete** |
| `core/src/grpc/server.rs` (989 LOC) | Tonic server; `PharmaCoreService` implements generated `PharmaCore` trait (:157); binds on `GRPC_PORT` (:965-989). ⚠️ `process_message` handler (:172-807) contains ~640 lines of business logic that must be transplanted, not deleted — see §7.1 | **Delete, but transplant ingestion logic first** |
| `core/src/grpc/bridge_client.rs` (158 LOC) | `BridgeClient` wrapper over generated `PharmaBridgeClient<Channel>` (:13,:55,:78); only method: `send_message` (:100) | **Delete** |
| `core/src/grpc/params.rs` (81 LOC) | `GrpcRepositories` / `GrpcDependencies` builder structs (:20,:49) | **Delete** |
| `core/src/lib.rs` (22 LOC) | `pub mod grpc;` (:10) | Edit — remove 1 line |
| `core/src/main.rs` (585 LOC) | grpc imports (:15-18); builds `BridgeClient` from `BRIDGE_GRPC_ADDR` (:326-354); reads `GRPC_PORT` (:396-399); builds service+deps (:408-451); runs `start_grpc_server` in tokio::select (:482-492,:514) | Heavy edit (~90 lines out, waBridge wiring in) |
| `core/Cargo.toml` | `tonic = "0.14.2"`, `prost = "0.14.1"`, `tonic-prost = "0.14.2"` (:93-96); build-dep `tonic-prost-build` (:182-183) | Edit — drop deps |
| `core/Cargo.lock` | tonic/prost family entries | Regenerate |
| `core/src/api/routes.rs` (613 LOC) | `use crate::grpc::BridgeClient` (:24); `AppState.bridge_client: Option<Arc<BridgeClient>>` (:60) + clone arm (:92) | Edit |
| `core/src/api/messaging.rs` (483 LOC) | `use crate::grpc::BridgeClientError` (:11); `POST /api/messages/send` calls `bridge.send_message(...)` (:179-185); maps `BridgeClientError::GrpcError` → HTTP 502 `GRPC_ERROR` (:224-231) | Rewrite send path → waBridge HTTP; validation/audit logic reusable |
| `core/crates/pharma-analysis/src/main.rs` (1,265 LOC) | Imports generated client types (:34); connects via `BRIDGE_GRPC_URL` (:652-660); calls `connect_match(...)` (:720-736) | Edit — retarget or drop ConnectMatch path |
| `core/src/metrics/mod.rs` (161 LOC) | Gauge `pharma_active_grpc_connections` in `set_active_connections()` (:79-82) — never called in production code, only by a test | Edit/remove gauge |
| `core/src/retry/mod.rs` (353 LOC) | `RetryConfig::for_grpc()` (:62-70) + unit-test asserts (:349-351) — no production caller | Minor edit (vestigial) |

---

## 3. Go side — entire `bridge/` tree dies (≈9,300 LOC)

Key files and their gRPC role:

| File | gRPC relevance |
|---|---|
| `bridge/go.mod` | `google.golang.org/grpc v1.78.0` (:17), `google.golang.org/protobuf v1.36.11` (:18); module `pharma-bridge` matches proto `go_package` (proto/pharma.proto:5) |
| `bridge/proto/pharma.pb.go`, `pharma_grpc.pb.go` | Generated stubs, committed to git (1,167 + 435 LOC) |
| `bridge/adapters/grpc/bridge_server.go` | Implements `pb.PharmaBridgeServer`: `ConnectMatch` (:39), `SendMessage` (:83) |
| `bridge/adapters/grpc/core_sender.go` | `pb.PharmaCoreClient` wrapper: startup `HealthCheck` ping (:48), `ProcessMessage` (:95), `GetMonitoredGroups` (:126), `SyncGroups` (:160); x-request-id trace metadata (:75-76) |
| `bridge/cmd/bridge/main.go` | fx wiring of CoreSender/BridgeServer (:68-69,:147-178); gRPC listener on `cfg.GRPC.Port` (:405-428) |
| `bridge/infra/config/config.go` | `GRPCConfig{CoreAddr, Port, ConnectTimeout}` (:29-33); defaults `localhost:50051` / `50052` (:152-153); viper prefix `BRIDGE` (:128-130) |
| `bridge/ports/outbound.go` | `MessageSink`/`GroupRepository`/`GroupSyncer` interfaces whose only production implementation is the gRPC CoreSender (:11-28, asserted at core_sender.go:180-182) |
| `bridge/adapters/resilience/retry_sender.go` (+test) | Retry buffer wrapping `MessageSink` (= CoreSender) |
| `bridge/app/bridge.go` | Consumes GroupRepo/GroupSyncer: `GetMonitoredGroups` (:215), `SyncGroups` (:258,:297) |

Largest removable items: `pharma.pb.go` (1,167), `edge_test.go` (563), `adapters/whatsapp/client.go` (513 — whatsmeow), `adapters/grpc/*` (651 incl. tests), `cmd/bridge/main.go` (428).

---

## 4. Call-site matrix per RPC

### PharmaCore (implemented in Rust, called from Go)

| RPC | Implementer | Caller(s) | Verdict |
|---|---|---|---|
| `ProcessMessage` | core/src/grpc/server.rs:172 | Go core_sender.go:95 (behind circuit breaker :68-70 + retry buffer) — trace ID via `x-request-id` metadata (server.rs:177-182 ↔ core_sender.go:75-76) | **Live ingress** — must be replaced by waBridge webhook/SSE consumer |
| `GetStats` | server.rs:810 | **Nobody.** Dashboard uses REST `/api/stats` (api/routes.rs:198) instead | **Dead code** |
| `HealthCheck` | server.rs:828 | Go core_sender.go:48 — one-shot startup ping only; monitoring scrapes HTTP `/metrics` on core:8081 (monitoring/prometheus/prometheus.yml:10-13), never gRPC health | Startup ping only — replaced by waBridge session status events |
| `GetMonitoredGroups` | server.rs:840 | Go core_sender.go:126 (impl of `ports.GroupRepository`), invoked from bridge/app/bridge.go:215 sync loop | Replaced: monitored JIDs must be read directly from DB/config by the new consumer |
| `SyncGroups` | server.rs:855 | Go core_sender.go:160, invoked from bridge.go:258,:297 (periodic + `POST /sync-groups` HTTP trigger, main.go:303-321) | No waBridge equivalent — see gap analysis in doc 03 |

### PharmaBridge (implemented in Go, called from Rust)

| RPC | Implementer | Caller(s) | Verdict |
|---|---|---|---|
| `ConnectMatch` | bridge_server.go:39 (intro + contact cards to operator) | Only `pharma-analysis auto-confirm --execute` CLI (main.rs:732). Core binary/API never calls it after confirming a match | **Dormant** — decide whether to rebuild against `POST /v1/messages` or drop |
| `SendMessage` | bridge_server.go:83 | `BridgeClient::send_message` (bridge_client.rs:133←:100) ← REST handler `POST /api/messages/send` (api/messaging.rs:179-185) ← frontend `frontend/src/api/messaging.ts:32-40` | **Live egress** — becomes `POST http://localhost:7171/v1/messages` |

Caller chains to re-wire:

```
frontend/src/api/messaging.ts → POST /api/messages/send → api/messaging.rs:143
    → BridgeClient (gRPC) → Go SendMessage        ⟹ becomes waBridge POST /v1/messages

pharma-analysis auto-confirm --execute → PharmaBridgeClient (gRPC)
    → Go ConnectMatch                             ⟹ becomes waBridge POST /v1/messages (or dropped)
```

---

## 5. Ports & env-key inventory

### Ports

| Port | Where | Fate |
|---|---|---|
| 50051 (core gRPC server) | docker-compose.yaml:57,:62; core/Dockerfile:56; main.rs:396-399; Readme.md:651 | Removed |
| 50052 (bridge gRPC server) | docker-compose.yaml:59,:105; bridge_client.rs:46; pharma-analysis main.rs:653; bridge config.go:152-153, config.yml:10-11 | Removed |
| 5050 (bridge HTTP) | Taskfile.yml:300,:304 health check | Removed with bridge |

### Env keys to retire

| Key | Sites |
|---|---|
| `BRIDGE_GRPC_CORE_ADDR` | .env.example:8, docker-compose.yaml:99, bridge config.go:128-153, config.yml:3,:10-11 |
| `BRIDGE_GRPC_ADDR` | docker-compose.yaml:59, core/src/main.rs:327 |
| `GRPC_PORT` | core/.env.example:8, docker-compose.yaml:57, main.rs:396, Readme.md:651 |
| `BRIDGE_GRPC_URL` | pharma-analysis main.rs:653 |
| `CORE_GRPC_PORT` | docs only (docs/COMPREHENSIVE_ANALYSIS.md:924) — matches no code |

⚠️ Three different env-var names for the same bridge address today (`BRIDGE_GRPC_ADDR`, `BRIDGE_GRPC_URL`, `BRIDGE_GRPC_CORE_ADDR`) — the waBridge migration should introduce exactly **one** canonical set.

### Compose/Docker touchpoints

- docker-compose.yaml:57-62 (core gRPC env + publish), :91-114 (whole `bridge` service), :105 (50052 host publish — comment confirms it existed for pharma-analysis).
- core/Dockerfile:13 (`protobuf-compiler` apt pkg), :21 (`COPY proto`), :56 (`EXPOSE ... 50051`).

---

## 6. Test impact

| File | Nature | Impact |
|---|---|---|
| bridge/adapters/grpc/bridge_server_test.go (260 LOC) | Tests `ConnectMatch`/`SendMessage` handlers against pb types | Dies with bridge |
| bridge/edge_test.go (563 LOC) | Race/edge tests via mock `MessageSink`/`GroupRepository` — no pb import | Dies with bridge |
| bridge config_test.go / retry_sender_test.go / app/bridge_test.go | Sink mocking; asserts `grpc.core_addr` default (config_test.go:21-22) | Die with bridge |
| core/tests/duplicate_handling.rs:301 | Comment-only reference ("Simulating the grpc server logic"); duplicates dedup logic without importing grpc | Survives (comment tweak) |
| core/tests/phase01_observability.rs:48 | Calls `set_active_connections(5)` → sets `pharma_active_grpc_connections` gauge | Needs edit if gauge removed |
| core/tests/* (all others incl. phase12_e2e.rs) | Exhaustive grep found **no** tonic/prost imports outside `core/src/grpc` and pharma-analysis main.rs:721 | Unaffected |
| core/src/api/messaging.rs:270-483 (in-file tests) | Validation/audit-log logic only; no `BridgeClient` use | Survive a send-path rewrite |

---

## 7. Non-obvious couplings (removal hazards)

1. **The gRPC `ProcessMessage` handler IS the ingestion pipeline.** core/src/grpc/server.rs:172-807 (~640 lines) contains group/participant resolution, duplicate detection, AI parsing spawn, offer/request creation, review queue, audit logs, WsEvent broadcasts, and match-queue enqueueing — all inline in the tonic handler. Deleting the file deletes this logic; it must be transplanted into whatever consumes waBridge events. (A newer parallel path — BatchProcessor/UnprocessedPoller workers at main.rs:232-297 — reads unprocessed rows from the DB.)
2. **`ConnectMatch` is wired to nothing live.** Its only caller is the offline analysis CLI; the operator-notification flow is dormant except via that tool.
3. **`GetStats` RPC is dead** — implemented, documented ("Dashboard metrics", Readme.md:524), zero callers.
4. **Grafana panel watches a gauge nothing sets.** Panel "Active gRPC Connections" queries `pharma_active_grpc_connections` (monitoring/grafana/dashboards/pharma-broker.json:534,:539); `set_active_connections` has no production caller (only core/tests/phase01_observability.rs:48).
5. **Frontend is fully insulated** — zero grpc/50051/50052 strings under `frontend/`; only REST `/api/messages/send` (frontend/src/api/messaging.ts:35-38).
6. **Trace propagation contract disappears**: Go injected `x-request-id` into gRPC metadata (core_sender.go:73-76), Rust extracted it (server.rs:176-182). Recreate over HTTP headers if correlation matters.
7. **Two different codegen workflows** (committed Go stubs vs ephemeral cargo OUT_DIR) both vanish; Docker build loses its `protobuf-compiler` dependency entirely.
8. **Docs reference a nonexistent file**: `002-grpc-communication.md` cited at docs/COMPREHENSIVE_ANALYSIS.md:1620 and docs/improvements/roadmap.md:84, but docs/architecture/ contains only `00-system-overview.md`.

---

## 8. Removal ledger summary

| Bucket | LOC |
|---|---|
| `core/src/grpc` module (delete) | 1,244 |
| `proto/pharma.proto` (delete) | 143 |
| `bridge/` tree (delete) | ≈ 9,299 |
| **Deleted outright** | **≈ 10,686** |
| Edited: main.rs (~90 lines), api/routes.rs, api/messaging.rs (send path), pharma-analysis main.rs, build.rs (delete), Cargo.toml(s), lib.rs, metrics/mod.rs, retry/mod.rs, Dockerfile, docker-compose.yaml, .env.example ×2, Taskfile.yml, docs | ~250–400 lines of edits |
