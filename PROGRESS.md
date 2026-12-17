# Progress

Ordered list of what is left, and the state of each. A slice is done when its own command is green,
it is merged into `develop`, pushed, verified on the remote, and its branch is deleted.

## Done

- Architecture map, whatsclaw gap list, rewrite plan (`docs/rewrite/01`-`03`).
- Slice 0: the app runs end to end - signed whatsclaw ingest, dedupe, reading, offer/request rows,
  media fetch through the server, login, create-user command (`docs/rewrite/04`-`07`).
- Slice 0r: offers and requests read through the oRPC contract; `listings` retired
  (`docs/rewrite/08`).

## Next, in order

1. **Send path** - `POST /api/messages/text` with `X-Api-Key` from config, contract `messaging.send`,
   the whatsclaw id stored for receipt matching. Done means: a signed-in send from the UI creates a
   message row, the gateway stub answers, and the receipt event updates its state.
2. **Raw messages module** - `GET /api/messages` page + `GET /api/messages/{id}`, delete, re-parse,
   bulk re-parse. Done means: the raw-messages page lists, opens, deletes and re-parses real rows.
3. **AI health** - `GET /api/ai/health` from the existing parser seam. Done means: the AI Health page
   shows the model's state instead of an error.
4. **Participants and groups** - tables for the whatsclaw sender and chat, group sync. Done means:
   every message carries its participant and group, and the groups page lists them.
5. **Medication master and aliases** - tables, curation procedures, the curation page. Done means:
   an alias can be attached to a master medication and a row shows its curated name.
6. **Priority medications** - table plus procedures. Done means: the page adds and removes them.
7. **Weights** - table plus procedures. Done means: the matching score reads stored weights.
8. **Matches** - matching procedures over offers/requests, match reviews, confirm/reject. Done means:
   the matches page and the review queue work on real matches.
9. **Supervision and audit** - table, procedures, the live feed. Done means: the supervision page
   shows real events.
10. **Dashboard stats** - one stats procedure behind `getStats`, then the dashboard's counters.
11. **API auth and serving** - the decision about how the SPA is served, session guard on `/api/*`,
    and the login screen the SPA uses. Done means: an unauthenticated request to `/api/*` is refused.
12. **Frontend type debt** - the pre-existing `tsc` errors in the matches and review-queue components,
    closed by the matches module.

## Next command

`cargo test --lib` in `server/`, then item 1 above.
