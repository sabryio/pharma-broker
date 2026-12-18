> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Frontend wiring: the running list

Every module in `frontend/src/api` gets a procedure, a server handler, and its page reading through
the contract client. The existing pages and components are not redesigned: done means the page
renders as it does today, with its data arriving over oRPC.

Contract procedures today: `listings.list`, `messages.list`, `offers.list`, `requests.list`.

## Status

| Module | Calls | Status |
| --- | --- | --- |
| `offers.ts` | 6 | pending - tables exist, first in the queue |
| `review-queue.ts` | 4 | pending - tables exist (matches, offers, requests) |
| `raw-messages.ts` | 9 | pending - `messages` table exists |
| `groups.ts` | 5 | pending |
| `curation.ts` | 9 | pending - needs medication master and alias tables |
| `match-reviews.ts` | 8 | pending |
| `supervision.ts` | 8 | pending |
| `priority-medications.ts` | 7 | pending - table exists in the old core, not yet here |
| `ai-health.ts` | 4 | pending |
| `participants.ts` | 2 | pending - table exists in the old core, not yet here |
| `weights.ts` | 2 | pending |
| `matching.ts` | 1 | pending |
| `messaging.ts` | 1 | pending - needs the whatsclaw send contract |

68 calls in total. `client.ts` is the shared axios instance and disappears when the last module
moves.

## Definition of done, per surface

1. The procedure in `frontend/contract` with its zod schemas.
2. The server handler and route in `server/`, with the response proven against the live server.
3. The module in `frontend/src/api` replaced by the contract client, the page unchanged visually.
4. A frame of the page, light and dark, from the app's own theme.
5. Committed on its own, so a new run starts from a known surface.

## Where the frontend stands

`frontend/` is untouched. The Inertia page under `server/resources/js/pages/Listings` is a reference
harness for the contract and is deleted once the offers and requests pages read through it.

## Known server-side gaps behind the list

- No tables yet for: medication master and aliases, participants, priority medications, weights,
  supervision/audit records. The old core had all of them; each is a migration plus a model.
- `messaging.ts` cannot be finished before the whatsclaw send contract arrives.
