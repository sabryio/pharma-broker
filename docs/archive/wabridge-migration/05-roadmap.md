> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Roadmap

> Analysis date: 2026-08-26 · Merges the waBridge migration ([03](03-migration-plan-wabridge.md)) with the quality findings ([04](04-code-quality-findings.md)) into one sequenced plan.
> Ordering principle: the migration's Phase 0 refactor *is* the highest-priority quality fix — do them once, not twice.

## Quick wins (week 1–2)

- [ ] **Extract ingestion pipeline** from `grpc/server.rs:172-807` into `core/src/ingest/` (`IngestionService`) with tonic as thin caller — kills duplication copy #1 of 4 and unlocks everything else · 2–3d
- [ ] Fix `RetryProcessor` result-discarding stub (`worker/retry_processor.rs:129-143`) so retried parses actually create offers/requests (route through the new service) · 0.5d
- [ ] Re-emit metrics from the extracted service (`record_message_received/offer_created/request_created/ai_parse*` — their only callers die with server.rs) · 0.5d
- [ ] Delete zero-risk dead code: `retry/mod.rs` (353), `queue/mod.rs` (339), db service layer (1,479), notify email+telegram (~600), `MatchingService`, unused domain types, 11 uncalled metric fns · 1d
- [ ] Retire gRPC-only cruft already dead today: `GetStats` RPC, `RetryConfig::for_grpc()`, Grafana "Active gRPC Connections" panel · 0.5d
- [ ] Duplicate-check helper (D2) + `Offer::from_parsed` constructors (D3,D4) on top of the new service · 1d

## Strategic (month 1)

### waBridge cutover (details in doc 03)
- [ ] Webhook receiver `POST /api/webhooks/wabridge`: raw-body HMAC-SHA256 verify (hmac/sha2 already deps) → event normalize → IngestionService; validate via waBridge console simulated deliveries · 2d
- [ ] `MessageSender` trait + waBridge HTTP impl (`POST /v1/messages`); keep `/api/messages/send` REST contract identical for the frontend · 1–2d
- [ ] Flip inbound source (stop tonic server), retarget/drop pharma-analysis ConnectMatch · 1d
- [ ] Deletion sweep: core/src/grpc, build.rs, proto/, tonic deps, Dockerfile/compose/env/Taskfile/docs edits (full ledger in doc 02 §8) · 1–2d
- [ ] Session-status surfacing: consume session events → new `WsEvent::SessionStatus` + dashboard badge (replaces deleted bridge QR page) · 1–2d

### Consolidation while touching the same files
- [ ] Unify medication-name normalization into one shared module in pharma-db (7 copies; cross-crate disagreement risk D6) · 1–2d
- [ ] One retry mechanism: DB retry_queue as canonical, delete poller `[retry:N]` markers (written by nobody), ai-client keeps repair-aware loop via `backoff` crate · 1d
- [ ] Decide auth story and wire it: JWT middleware exists unwired vs open CORS-any router; at minimum protect mutating `/api` routes · 1–2d
- [ ] Mount or delete rate limiter (`governor` recommended); fix embedding-cache eviction (unbounded growth) · 1d
- [ ] Rewrite root `.env.example`; single canonical `WABRIDGE_*` set replacing three competing gRPC addr vars · 0.5d

## Long-term (quarter)

- [ ] Config consolidation onto the unused `config` crate (34 `from_env()` loaders, staged per subsystem)
- [ ] Media messages end-to-end (`/v1/media/upload` → image/document offers) — new product capability the old stack couldn't do
- [ ] Populate `reply_to_*` context from incoming payloads → richer AI parse (fields have been null since forever; Go bridge never set them)
- [ ] Group metadata strategy: accept JID-as-name degradation, confirm waBridge group-listing surface, or extend your daemon with `GET /v1/groups`
- [ ] ApiResult error-mapping helper across ~93 sites; WorkerLoop scaffold for 5 workers; test-fixture commons
- [ ] reqwest version alignment; lazy_static → LazyLock; dual model-vocabulary cleanup (R5)
- [ ] Optional SSE consumer mode for dev environments (`WABRIDGE_USE_SSE`)
- [ ] Prometheus scrape of host waBridge (needs host.docker.internal target) + webhook delivery-history alerts

## Suggested execution order (dependency-aware)

```
Extract IngestionService ──► webhook receiver ──► flip inbound ──► deletion sweep
        │                                                        │
        ├──► RetryProcessor fix                                   ├──► docs/config sweep
        ├──► metrics re-emission                                  └──► session status UX
        └──► dup-check/constructors helpers
```

Everything in Quick wins is safe pre-migration work that shrinks the cutover diff. The auth decision is independent of the transport swap but cheapest to land while the router is being edited anyway.

**Totals**: quick wins ≈ 6–8 days · strategic ≈ 8–11 days · long-term = opportunistic. Net codebase change after strategic phase: **≈ −15% LOC, −3 network mechanisms, −1 language**.
