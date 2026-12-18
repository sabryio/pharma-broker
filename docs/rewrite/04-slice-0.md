> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Slice 0: what runs today

The first vertical slice of the rewrite: a signed whatsclaw webhook in, a parsed listing out, read
through the oRPC contract. Everything below was run on this machine, not written and hoped for.

## What is in the tree

```
server/                      Laravel for Rust app (laravel-rust 0.4.0), replaces core/ and bridge/
  src/app.rs                 Application::configure: routes, migrations, health at /up
  src/routes/webhooks.rs     POST /webhooks/whatsclaw behind the signature middleware
  src/routes/api.rs          GET /api/listings, GET /api/messages
  src/http/middleware/       verify_whatsclaw_signature (HMAC-SHA256 over the raw body)
  src/http/handlers/         whatsclaw_webhooks, listings, messages
  src/jobs/parse_message.rs  queued job: message -> listing
  src/actions/parse.rs       the deterministic Arabic reader, with unit tests
  src/models/                Message, Listing (+ ListingKind enum)
  src/config/whatsclaw.rs    base URL, session key, webhook secret, operator JID
  database/migrations/       messages, listings
  tests/whatsclaw_ingest.rs  HTTP tests: signed, repeated, wrong signature, non-listing
frontend/contract/           the oRPC contract (zod + oc.route), the typed client, conformance check
docs/rewrite/                map, gap list, plan
```

## Commands that were run, and what they printed

```
cargo check --lib            -> clean
cargo test --lib             -> 5 passed; 0 failed   (the Arabic parser)
./target/debug/pharma-broker migrate   -> 6 migrations ran
```

Then the server and a queue worker, with SQLite as the local database:

```
POST /webhooks/whatsclaw (signed)  -> {"status":"accepted","message_id":1}
GET  /api/listings                 -> [{"kind":"offer","medication_name":"اوجمنتين",
                                       "quantity":"20 علبه","price":"95","confidence":85,...}]
POST /webhooks/whatsclaw (again)   -> {"status":"duplicate"}
POST /webhooks/whatsclaw (bad sig) -> 401
```

And through the contract, from TypeScript:

```
npx tsx src/check-against-server.ts  -> ok: 1 listing(s), 1 message(s) match the contract
npx tsx src/smoke.ts                 -> offer  اوجمنتين  20 علبه  95  85%
                                        client ok: 1 listing(s) through the oRPC contract
npx tsc --noEmit                     -> clean
```

The parser, in `src/actions/parse.rs`, folds the spelling variants Egyptian posts mix, reads the
intent word (متوفر/متاح/موجود vs محتاج/مطلوب), the quantity with its unit, the price, and keeps the
medication name; it returns nothing for a message that is neither an offer nor a request.

## What is not done yet, and is named rather than removed

- **The webhook contract is ours, not whatsclaw's.** `x-whatsclaw-signature: sha256=<hex>` over the
  raw body, and the payload field names in `whatsclaw_webhooks.rs`, are the shape this ingest was
  built against while the real contract is unread. Both live in one file each; replacing them is a
  single edit, and `docs/rewrite/02-whatsclaw-gap.md` lists exactly what is needed.
- **The React page is not built.** The contract and the typed client exist and are verified against
  the running server; no page calls them yet. That is the next thing to write, in
  `server/resources/js` first (the framework's Inertia + React + Vite toolchain) before the 13
  dashboard routes move over.
- **The HTTP tests in `tests/whatsclaw_ingest.rs` were not executed here.** They need PostgreSQL,
  because the framework's `refresh_database` builds per-test copies on Postgres or MySQL, and this
  machine has only the Postgres client. They are written and are the gate for the first machine with
  a database server.
- **The parser is deterministic, not AI.** It is the seam the AI parser replaces in Phase 2 behind
  the same `parse` call.
