# Gap list: a whatsclaw-backed ingest

## What is known about whatsclaw (from this Instinct's own record of building it)

whatsclaw is Sabry's WhatsApp gateway: it links WhatsApp sessions and exposes an HTTP API with
per-session API keys, send/receive, reactions, read receipts, presence, media types, edit/delete,
a SQLite-backed send queue with retries, and webhooks. Facts recorded while it was built:

- send is `200` synchronous by default; `Prefer: respond-async` returns `202` and queues the message;
- the queue is per session, SQLite, retry with backoff from 5 s to 30 min, 6 attempts; waiting for the
  session to connect does not consume an attempt; a crash mid-send marks the message `failed` and it
  is not retried;
- queue routes: `GET /api/queue`, `GET /api/queue/{id}`, `DELETE /api/queue/{id}` (cancel);
- outbound message types: text, sticker, location, contact, poll, plus edit (text only, 15 min) and
  delete-for-everyone;
- inbound webhooks deliver a type per message; wa-campainer consumes that contract;
- no number validation and no rate limit inside whatsclaw, by Sabry's explicit decision
  (`/memory/knowledge/decisions/whatsapp-number-check.md`): pacing is the caller's job.

## What is not reachable, and therefore not guessed

`github.com/sabryio/whatsclaw` is private (clone asks for credentials; the GitHub API returns 404).
`github.com/sabryio/meditrack`, which contains a working whatsclaw client, is private too. So the
following are open questions, not assumptions to code against:

1. **Webhook payload shape.** Exact JSON for an inbound message: message id, chat/group JID, group
   name, sender JID/phone/pushname, timestamp, type, text, quoted/reply context, media descriptors.
2. **Webhook authentication.** Header name, HMAC algorithm and secret source, timestamp tolerance,
   replay window. (The Go bridge had none of this: it was a gRPC peer on a private network.)
3. **Delivery semantics.** At-least-once or at-most-once, retry schedule, ordering guarantees per
   chat. Determines whether dedupe must be persistent (planned: yes) and whether out-of-order
   messages need a sequence guard.
4. **Which session.** Session id / API key selection per deployment, and an endpoint to read the
   session's link status so the dashboard can show "number not linked" instead of silently receiving
   nothing.
5. **Group discovery.** Is there an endpoint listing joined groups with participants (the bridge got
   this from whatsmeow)? Without it, group filtering has to be a manually maintained JID list.
6. **History and backfill.** Whether whatsclaw replays history on link, and how to request it. The
   bridge had its own history-sync handler with a 5-minute cooldown and a 24 h max age.
7. **Media.** Whether inbound media arrives as a URL, a webhook with bytes, or a separate download
   call. The bridge only ever handled text, so today nothing depends on it, but a parsed offer with
   a photo attached is a plausible next step.
8. **Outbound message kinds we need.** Text (yes) and a **contact card** (the bridge sent vCards for
   the offerer and requester in `ConnectMatch`). If whatsclaw's `contact` type sends a vCard, the
   match notification survives as-is; if not, it becomes two phone numbers in a text message.
9. **Send status feedback.** Whether whatsclaw posts a delivery/failure webhook, or whether we must
   poll `GET /api/queue/{id}`. Needed to write `sent`/`failed` into our audit trail.
10. **Health.** A status endpoint to poll for silence detection (the bridge had `/health` and a
    reconnector; with whatsclaw, a dead session is invisible unless we watch for it).

## What this changes in the design

- Ingest becomes **HTTP + webhook** instead of a persistent gRPC stream, so the ingest port must be
  idempotent: a unique index on the whatsclaw message id, an upsert-or-skip on arrival, and a job
  that is safe to run twice.
- Signature verification and replay protection move into our code (middleware), not whatsclaw's.
- Outbound pacing returns to us: whatsclaw deliberately does not rate-limit, so pharma-broker keeps
  its own limiter for contact cards and any broadcast.
- Pairing/QR leaves our surface entirely; the dashboard shows session status instead of a QR page.

## What is needed to close the gaps

One of:

- read access to the whatsclaw repo (a zip or bundle is enough), or
- its OpenAPI document / route list, or
- the webhook payload samples wa-campainer already consumes plus the send call it makes, or
- Sabry pointing at the file(s) that define the contract.

Until then the ingest and send sides are built behind ports with a fake transport that speaks the
documented subset above, so the slice runs end to end and only the adapter's body changes when the
contract arrives.
