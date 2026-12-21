> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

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
5. **Group discovery.** ~~Is there an endpoint listing joined groups with participants (the bridge got
   this from whatsmeow)? Without it, group filtering has to be a manually maintained JID list.~~
   **Resolved 21 December, from the gateway's own router and domain type, not from memory.** There is a
   list, and there are no participants in it. `GET /api/groups` takes the session key
   (`apps/backend/crates/presentation/src/routes.rs:216`) and answers `Vec<GroupInfo>`, and `GroupInfo`
   in `apps/backend/crates/domain/src/groups.rs` is `{ id, subject, participant_count, kind, parent }`:
   the subject is `null` when WhatsApp gave none, `participant_count` is `null` when WhatsApp did not
   say, `kind` separates a standalone group from a community and its subgroups, and the type's own
   documentation says "no member list". `GET /api/groups/{group_id}` answers the same shape for one
   group, and `/members` is `POST` and `DELETE` - add and remove - never a read. So the JID list does
   not have to be maintained by hand, a count is available per group, and *who* is in a group is not
   available at all. The consumer contract already listed `/api/groups/…` in its auth table (§1)
   without documenting the shapes; the router is what settles it, as that document's §8 says.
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

## Resolved: the consumer contract doc

whatsclaw now publishes `apps/backend/docs/consumer-contract.md` (main `d32a490`, doc landed in
`7e9a577`), every claim citing file:line. This Instinct cannot open the whatsclaw repo, so the facts
below are recorded from the report that relayed the doc, not from reading it directly - the next run
should confirm each against the doc before wiring, and cite the lines it used.

What changes in this plan:

- **Inbound messages arrive by webhook**, as this ingest already assumed: the consumer verifies the
  four `X-Whatsclaw-*` headers with a signature over `"<timestamp>.<raw body>"`, answers 2xx/4xx/5xx
  with the meanings the doc gives, and the sender retries on a seven-attempt ladder with jitter.
  `GET /api/stream` is a separate consumer for session status only - `session.connected`,
  `session.disconnected` - not the message path. campclaw does exactly this today
  (`apps/api/src/whatsapp.rs`, `apps/api/src/http/handlers/inbound.rs`).
- **Outbound is `POST /api/messages/text`** with `{"to","text"}`; media goes over multipart. There is
  no `/v1/media/upload`.
- **Three ids, and only one is ours.** The envelope `id` is the delivery id (UUIDv7), stable across
  retries of that delivery only. `data.message.id` is whatsclaw's own row id and the one to ingest
  on: a WhatsApp redelivery is deduped on (session, direction, provider_message_id) and returns the
  existing row with no second delivery. `data.message.provider_message_id` is WhatsApp's, which
  receipts refer to. Both whatsclaw ids are SQLite rows, so a re-pair does not change them, and
  outbound sends share the id space.
- **Media** is at `data.message.media`, fetched from `GET /api/messages/{id}/media` with the session
  key. Reading a top-level `media` field would silently never see a picture.
- **No catch-up by polling.** The message list takes a `before` cursor and no `since` cursor, so a
  poller cannot enumerate what arrived while it was down. Recovery is the gateway's deliveries list
  and replay, which this app makes safe to run twice through `webhook_inbox` (one row per delivery id,
  with attempts and state) and the sender's own seven-attempt ladder before that.
  **Not the stream** - corrected 2026-12-21: this line used to say "the stream plus the deliveries
  list and replay", and the stream cannot be part of it. The contract's §6, quoted further down this
  same document, says `GET /api/stream` has no delivery history; a stream you were not connected to
  told you nothing. It is a second way to hear live session events, not a way to hear what was missed,
  and nothing in this app consumes it.
- **Unsettled, and to be left open rather than encoded around:** a group sender may be identified by
  neither number nor JID; `group_name` is a best-effort cache hit; `session.disconnected` carries
  `{"status"}` only, with a reason code requested.

What this means for the code that exists: the webhook route, its signature middleware and the
`session_key`/delivery shape were built against a surface that does not exist. They are the right
shape for a port - a verified inbound event in, a dedupe on the message id, a queued read - but the
transport around them has to become an SSE consumer keyed on `data.message.id`, and the send path
becomes `POST /api/messages/text`.

## Resolved: wired against the contract document itself

`apps/backend/docs/consumer-contract.md` (whatsclaw main `4bf2bc3`, blob `49159fc5`) is now in hand
and the ingest is built against it, with the lines it came from:

- **Headers and signature** - `X-Whatsclaw-Event`, `X-Whatsclaw-Delivery`, `X-Whatsclaw-Timestamp`,
  `X-Whatsclaw-Signature` = `v1=` + hex HMAC-SHA256 of `"<timestamp>.<raw body>"` keyed with the
  session's webhook secret (doc §5, `webhook_service.rs:342-350`, `:38`). Verified against the raw
  bytes and compared in constant time.
- **Envelope** - `{id, type, created_at, session_id, data}` (doc §5, `webhook_service.rs:52-67`).
- **Ingest key** - `data.message.id`, whatsclaw's own row id, because a WhatsApp redelivery is
  deduped on (session, direction, `provider_message_id`) and returns the existing row (doc §6,
  `message_store.rs:162-177,186-241`). `provider_message_id` is stored beside it because receipts
  refer to it.
- **Media** - `data.message.media` and `data.message.media_refused`, stored as the descriptors they
  are; the bytes need `GET /api/messages/{id}/media` with the session key (doc §5, §7.5).
- **Answer semantics** - 2xx delivered, 4xx terminal (so a body we cannot parse is a 422 and dies
  rather than retrying), 5xx retried on the seven-attempt ladder (doc §5).
- **Session events** - `session.connected` logged; `session.disconnected` carries
  `{"status","reason"}` with the closed eight codes (doc §5, `crates/domain/src/models.rs:19-46`),
  classified in `src/actions/session_events.rs`: `connection_lost` and `connect_failed` retryable,
  `logged_out`, `account_locked`, `temp_banned`, `credentials_expired` and `client_outdated` need a
  person, `requested` neither, and a `null` reason treated as a drop rather than an account problem.
- **The stream is not the ingest path** - `GET /api/stream` has no delivery history (doc §6), so it
  is not used for messages.

Still open from the doc's own list: the sender may be identified by neither number nor JID (§7.3),
`group_name` is a best-effort cache hit (§7.4), and there is no signed media URL (§7.5). Field names
inside `data.message` are not enumerated in the doc, so the handler accepts the spellings it knows
(`group_jid`/`chat_jid`, `sender_number`/`sender_phone`, `text`/`body`/`content`) and records what it
cannot map rather than dropping the delivery.
