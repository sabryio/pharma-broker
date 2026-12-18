> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Current Architecture

> Analysis date: 2026-08-26 · Working tree at commit `faae73c` (main)
> Companion docs: [02 gRPC Inventory](02-grpc-usage-inventory.md) · [03 Migration Plan](03-migration-plan-wabridge.md) · [04 Code Quality](04-code-quality-findings.md) · [05 Roadmap](05-roadmap.md)

## Stack

| Layer | Technology | Evidence |
|---|---|---|
| Core engine | Rust, tokio; tonic 0.14.2 / prost 0.14.1 (gRPC); axum 0.8.8 (REST+WS); reqwest 0.13.1; SeaORM/Postgres | core/Cargo.toml:89-96,:139-140 |
| WhatsApp bridge | Go 1.24, whatsmeow SDK, grpc v1.78.0, gin HTTP (:5050), SQLite session store | bridge/go.mod:17-18, bridge/adapters/whatsapp/client.go:43 |
| Contract | `proto/pharma.proto` — `PharmaCore` (bridge→core), `PharmaBridge` (core→bridge) | proto/pharma.proto:8,:26 |
| Frontend | React + Vite, talks REST (`:8082`) + WebSocket (`/ws`) only | frontend/src/api/client.ts:4, docker-compose.yaml:125 |
| Data | Postgres 5432 (host bind `./data/postgres`); Redis service commented out | docker-compose.yaml:5-28,:30-42 |
| Monitoring | Prometheus scrapes `core:8081/metrics`; Grafana dashboards on core-emitted `pharma_*` series | monitoring/prometheus/prometheus.yml:10-13 |
| AI | Local model gateway via Docker Model Runner (qwen/ministral/gemma/embedding), consumed by `ai-client` crate over HTTP | docker-compose.yaml:76-89 |

## Components (current)

```mermaid
flowchart LR
    subgraph WA["WhatsApp"]
        W[Groups / users]
    end
    subgraph Bridge["🟦 Go Bridge — bridge/ (~9,300 LOC, dies)"]
        WM[whatsmeow client<br/>adapters/whatsapp]
        APP[app.Bridge<br/>filters · sharding · gates]
        DEDUP[deduplicator<br/>in-memory]
        RES[resilience<br/>circuit breaker + retry buffer]
        CS[CoreSender<br/>gRPC client]
        BGS[BridgeServer<br/>gRPC server :50052]
        QRH[QR handler :5050]
    end
    subgraph Core["🦀 Rust Core — core/"]
        GS[PharmaCoreService<br/>tonic :50051<br/>⚠️ ingestion logic inline]
        ING[parse → dedup → offer/request<br/>→ match queue → WS broadcast]
        API[axum REST :8081⇒8082<br/>~120 /api routes]
        BC[BridgeClient<br/>gRPC client]
        WORKERS[MatchProcessor · AutoApprove<br/>BatchProcessor · RetryProcessor · Janitor]
        DB[(Postgres)]
        WSV[/WS broadcast channel(100)/]
    end
    FE["🖥️ React frontend :3000"]

    W <--> WM
    WM --> APP --> DEDUP --> RES --> CS
    CS -->|"ProcessMessage<br/>GetMonitoredGroups · SyncGroups"| GS
    BGS -->|"SendMessage · ConnectMatch"| WM
    GS --> ING --> DB
    ING --> WSV
    WORKERS <--> DB
    API --- DB
    API -->|"POST /api/messages/send"| BC -->|"SendMessage"| BGS
    API --> WSV
    FE -->|REST + WS :8082| API
    QRH --- W
```

## Inbound data flow (message ingestion)

The full 27-step trace lives in the analysis notes; the essential chain:

1. whatsmeow event → domain message (LID→phone resolution) — `bridge/adapters/whatsapp/client.go:185-250`
2. Channel (cap 1000) → route by hash(GroupJID) into 20 ordered workers — `bridge/app/bridge.go:112-142`
3. Gates: group-only, skip own, non-empty content, monitored-group cache, rate limit (1000/min), in-memory dedup (sender+sha256(content), 10s window) — `bridge/app/bridge.go:168-210`
4. Retry-buffer decorator → gRPC `ProcessMessage(RawMessage)` with `x-request-id` metadata — `bridge/adapters/resilience/retry_sender.go`, `core_sender.go:68-110`
5. **Core handler = the ingestion pipeline itself** (~640 lines inline in the tonic handler): group auto-create (`monitoring=true` default) → participant upsert → raw_messages insert (PK-duplicate tolerated as success) → spawned AI parse task (RAG top-5 mappings → ai_client.parse) → priority score → confidence gating (accept / review queue / reject) → offer/request creation with exact+semantic dedup (≤10 min, embedding ≥0.95) → match-queue enqueue → WS broadcasts — `core/src/grpc/server.rs:172-807`
6. Downstream workers drain the queue: MatchProcessor (matching engine → Matches → `NewMatch` broadcast), AutoApproveWorker, RetryProcessor (AI-parse-failure recovery via `retry_queue_items`, backoff, started main.rs:300-314), BatchProcessor+UnprocessedPoller (alternate batched parse path), Janitor — `core/src/main.rs:190-314`

```mermaid
sequenceDiagram
    participant WA as WhatsApp
    participant Br as Go Bridge
    participant GS as tonic PharmaCoreService
    participant DB as Postgres
    participant BG as AI parse task
    participant MQ as MatchProcessor
    participant WS as Frontend /ws
    WA->>Br: message event
    Br->>Br: filters + rate-limit + dedup (in-mem)
    Br->>GS: ProcessMessage(RawMessage)
    GS->>DB: group/participant upsert, raw_messages insert
    GS-->>Br: success ack
    GS->>BG: spawn (RAG → ai_client.parse)
    alt AI fails
        BG->>DB: retry_queue_items.enqueue(FailureReason)
    else parsed
        BG->>DB: offers/requests (+exact+semantic dedup)
        BG->>WS: NewOffer/NewRequest/ReviewQueued
        BG->>DB: match_queue.enqueue(priority)
    end
    MQ->>DB: poll match_queue → MatchingEngine → matches
    MQ->>WS: NewMatch
```

**Key structural fact:** steps of stage 5 are not in a service layer — they live inside the gRPC transport handler (`server.rs:172-807`). Removing tonic without first extracting this logic destroys the product's core behavior. A second, parallel ingestion path (UnprocessedPoller → BatchProcessor over `raw_messages.get_unprocessed`) already exists and reads from the DB instead of the transport.

## Outbound data flow (sending to WhatsApp)

There is exactly **one live outbound path**:

```
frontend/src/api/messaging.ts:32-40
  → POST /api/messages/send            core/src/api/routes.rs:113-116
  → validation (JID shape, ≤4096 chars) core/src/api/messaging.rs:113-138
  → BridgeClient::send_message          core/src/grpc/bridge_client.rs:100-148
  → Go SendMessage → plain text only    bridge/adapters/grpc/bridge_server.go:83-143
```

- `ConnectMatch` (operator intro + two VCard contact cards) is implemented Go-side but has exactly one caller: the offline `pharma-analysis auto-confirm --execute` CLI (`core/crates/pharma-analysis/src/main.rs:34,:721,:732`). The live confirm-match flow never notifies anyone.
- Send failures map to HTTP statuses + audit log; they do **not** feed the retry queue (that machinery is inbound-AI-parse only).
- Media sending does not exist anywhere today.

## Session / QR lifecycle (today)

- Pairing: QR loop via whatsmeow `GetQRChannel`, retries ≤5; state machine `waiting→ready→scanning/paired/timeout/error`; terminal render + web UI on gin `:5050` (`GET /qr`, `/qr/json`, `/qr/ws`) — `bridge/qr/handler.go:24-33,:230-307`
- Persistence: SQLite device store at `BRIDGE_WHATSAPP_STORE_PATH` (compose volume `bridge_data`)
- Reconnect: whatsmeow internal auto-reconnect; the custom `bridge/reconnector` package is **never wired into composition root** (only edge_test.go uses it)
- Core/frontend have **no session-status surface**: `WsEvent` carries nothing about connection state; core learns of bridge connectivity only through a one-shot startup HealthCheck ping (`core_sender.go:48-57`)

## Observability

- Prometheus scrapes only core (`core:8081/metrics`); the bridge scrape job is commented out ("doesn't expose metrics yet") — monitoring/prometheus/prometheus.yml:15-19
- Grafana panel "Active gRPC Connections" queries `pharma_active_grpc_connections`, which no production code sets — pharma-broker.json:534,:539
- AI health dashboard (`/api/ai-health*`) and pipeline analytics endpoints are independent of the transport — unaffected by migration

## Target architecture (preview)

Full detail and step-by-step plan in [03 Migration Plan](03-migration-plan-wabridge.md):

```mermaid
flowchart LR
    W[WhatsApp] <--> WB["waBridge daemon (host)<br/>localhost:7171<br/>sessions · x-api-key"]
    WB -->|"webhook POST<br/>X-Webhook-Signature HMAC-SHA256"| HOOK["axum webhook receiver<br/>core/src/api"]
    WB <-->|"SSE GET /v1/events<br/>(fallback / dev)"| SSE[SSE consumer task]
    subgraph Core["🦀 Rust Core"]
        ING2[ingestion pipeline<br/>extracted from server.rs]
        OUT[outbound client<br/>reqwest POST /v1/messages]
        API2[REST :8081⇒8082 + /ws]
        DB2[(Postgres)]
    end
    HOOK --> ING2 --> DB2
    SSE --> ING2
    OUT -->|"text · image · video · document"| WB
    FE["🖥️ frontend :3000"] --> API2
```

Net effect: ~10,700 LOC deleted, one network hop per direction over plain HTTPS/HTTP+JSON, WhatsApp connectivity becomes an external daemon concern (pairing at its console, session status via events).
