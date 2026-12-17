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

1. **Raw messages module** - list, detail, delete (409 behind an offer or a request), re-read and
   the two bulk calls (delete, re-read) are on the contract and wired, and the list narrows by
   search (body, peer, chat) and sorts by time, and every row says whether it has been read
   (`processed`, computed from the reading that exists, never stored) and why a reading failed
   (`reading_error`). The Status column is back, now showing a value the server computed. Still
   open, with the decision made:
   - **Status and date filters, and the failed-message list**: use raw SQL (`connection.query(..)`
     with `try_get`), because this framework's model query builder has no join, no exists, and will
     not compare a timestamp column against a string. The definition of "processed" lives in ONE
     place - one SQL expression - and the derived flag on the list rows reads it too, so the list
     itself moves to the same raw path. No stored flag, and no second definition inside the query.
   - **Mark-processed is removed, not pending**: a flag derived from a reading has nothing to mark.
     Removing it touches four files (the api function, its two hooks with their optimistic-update
     paths, the action-bar entry and the page's handler); it is the first thing the next slice does,
     because a half-removed button is worse than either state. The Status column is hidden rather than filled with
   "unknown" until that flag exists.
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

## Closed, with what it was

- The fast-check property test: the property was right, the generator was wrong. `fc.date()` can
  produce an Invalid Date and `.toISOString()` threw inside the generator, so it failed on roughly
  one run in three. Fixed with `{ noInvalidDate: true }`; six consecutive runs green, whole suite 43.
- The theme harness ran. The dashboard has ONE palette: `:root` in `src/styles.css` is the Deep Night
  theme and `.dark` only repeats it "for compatibility", so light and dark render identically. The
  harness refused to file the same picture twice and, given `--single-palette`, saved one honest
  frame per page (`/downloads/offers.png`, `/downloads/requests.png`). A light mode would need a
  palette that does not exist; that is a design decision for Sabry, not a bug to invent around.

## Next command

`cd server && cargo test --lib` then `cargo clippy --workspace --all-targets -- -D warnings`, then
item 1 above (raw messages).
