# Progress

Ordered list of what is left, and the state of each. A slice is done when its own command is green,
it is merged into `develop`, pushed, verified on the remote, and its branch is deleted.

## Done

- Architecture map, whatsclaw gap list, rewrite plan (`docs/rewrite/01`-`03`).
- Slice 0: the app runs end to end - signed whatsclaw ingest, dedupe, reading, offer/request rows,
  media fetch through the server, login, create-user command (`docs/rewrite/04`-`07`).
- Slice 0r: offers and requests read through the oRPC contract; `listings` retired
  (`docs/rewrite/08`). Tests run for real: the media tests were never awaited and now are, on an
  in-memory sqlite database; the adapter tests are collected.
- Slice 0s: the send path. `POST /api/messages/text` with `X-Api-Key` from config, one message row
  written after the gateway answers, carrying either whatsclaw's id and the sent state or the
  failure code the screen shows. Proved live both ways (sent, and a refused connection recorded as
  `failed`).
- Slice 0v: the webhook receiver answers before the work. The message row is the only synchronous
  write; the reading and the media fetch are queued from a task spawned after the response, so a slow
  reader cannot hold up whatsclaw's fan-out to the other endpoints on the session. The whole test
  suite runs green for the first time - `cargo test` across all targets, not just `--lib`.
- Slice 0t: the contract client is built on first use, so importing a module no longer needs a
  browser; the send-path hook tests collect again.

## Next, in order

1. **Raw messages module** - `GET /api/messages` page + `GET /api/messages/{id}`, delete, re-parse,
   bulk re-parse. Done means: the raw-messages page lists, opens, deletes and re-parses real rows.
2. **AI health** - `GET /api/ai/health` from the existing parser seam. Done means: the AI Health page
   shows the model's state instead of an error.
3. **Participants and groups** - tables for the whatsclaw sender and chat, group sync. Done means:
   every message carries its participant and group, and the groups page lists them.
4. **Medication master and aliases** - tables, curation procedures, the curation page. Done means:
   an alias can be attached to a master medication and a row shows its curated name.
5. **Priority medications** - table plus procedures. Done means: the page adds and removes them.
6. **Weights** - table plus procedures. Done means: the matching score reads stored weights.
7. **Matches** - matching procedures over offers/requests, match reviews, confirm/reject. Done means:
   the matches page and the review queue work on real matches.
8. **Supervision and audit** - table, procedures, the live feed. Done means: the supervision page
   shows real events.
9. **Dashboard stats** - one stats procedure behind `getStats`, then the dashboard's counters.
10. **API auth and serving** - the decision about how the SPA is served, session guard on `/api/*`,
    and the login screen the SPA uses. Done means: an unauthenticated request to `/api/*` is refused.
11. **Frontend type debt** - the pre-existing `tsc` errors in the matches and review-queue components,
    closed by the matches module.

## Open, with the decision made

- The pre-existing fast-check property test in `src/schema/__tests__/recording-export.test.ts`
  (Property 7, "valid export format with correct version") fails. It is red independently of these
  slices, but red is not normal: decide whether the property asserts something the exporter does not
  promise, or whether it found a real edge, say which, and fix it - cheapest inside the debug
  recordings area, so pair it with the module that touches those types.
- The light/dark screenshots are still unproven: `scripts/screenshot-themes.mjs` exists and refuses
  an identical pair, but it has not been run since it was written. Run it before any visual claim.

## Next command

`cd server && cargo test --lib` then `cargo clippy --workspace --all-targets -- -D warnings`, then
item 1 above (raw messages).
