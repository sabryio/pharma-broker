> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Slice 0r - offers and requests through the contract

## What changed

The two list pages in `frontend/` now read the server through the oRPC contract instead of the old
REST calls, and the `listings` table is gone.

- `server/src/routes/api.rs` - `GET /api/offers` and `GET /api/requests` answer a page of rows plus
  the total, using the framework's `paginate`, so the count and the page come from one query path.
- `server/src/http/pages.rs` - one `PageQuery` (`per_page`) and one `page_size` clamp (1..100) for
  every list route. The page number comes from the request's `page` parameter, which `paginate`
  reads itself.
- `server/database/migrations/2026_12_17_000001_create_listings_table.rs` - deleted, together with
  `models/listing.rs` and `http/handlers/listings.rs`. `listings` duplicated `offers` and `requests`
  row for row and nothing read it. This is the one place the in-place rule could not apply: a table
  is removed by removing the migration that creates it, since the rules forbid a corrective
  migration. The `ListingKind` the reader produces was not a table concept, so it moved to
  `models/message_reading.rs` as `ReadingKind`.
- `server/src/jobs/parse_message.rs` - writes the reading, then the offer or the request. The third
  copy of the same row is gone.
- `frontend/contract/src/contract.ts` - `listings.list` removed; `offers.list` and `requests.list`
  take `{ page, per_page }` and answer `{ data, total, per_page, current_page, last_page }`.
- `frontend/src/api/offer-adapters.ts` - the one place where a lean API row becomes the shape the
  pages render. Fields the rewrite has no column for yet (participant, group, urgency, match count)
  are filled with documented empties here rather than in the components.
- `frontend/src/api/offers.ts` - the pages' `limit`/`offset` become `page`/`per_page`; the old REST
  helpers for stats, reclassify and re-parse now say plainly that they are not on the contract yet
  instead of calling routes that no longer exist.
- `frontend/vite.config.ts` - the `/api` proxy points at the Rust server (127.0.0.1:8000, or
  `API_URL`), and `@contract` resolves to the contract package.
- The minimal Inertia page (`resources/js/pages/Listings/Index.tsx`, `listings_page.rs`, the
  `/listings` web route, and the contract's `ListingsPage`) is deleted: `frontend/` is now the only
  listing UI.

## Proof

- `cargo test --lib` - 16 tests pass, including the new page-size clamp test, which goes red if the
  clamp is removed.
- `npx vitest run` - the adapter tests: page arithmetic, and the offer/request status translation,
  including that a fulfilled request stays distinct from a matched one.
- `npx vite build` - the app builds.
- Live: signed-in browser at `/offers` and `/requests` against the running server, light and dark,
  showing the real rows through the contract (`/downloads/offers-light.png`, `offers-dark.png`,
  `requests-light.png`, `requests-dark.png`).

## Left open, deliberately

- `GET /api/*` is not behind a session guard yet. The pages authenticate nowhere; making the API
  private needs a decision about how the SPA is served in production (same origin as the server, or
  a token). Recorded as the first item after the modules.
- `tsc --noEmit` reports pre-existing errors in `src/components/matches/*`, `src/components/review-queue/*`,
  `src/routes/raw-messages.tsx`, `src/routes/review-queue.tsx` and `src/test/factories/*` - all about
  the match types, none of them from this slice. `vite build` is the gate that passes today; the
  type errors belong to the matches module, where those shapes get built.
