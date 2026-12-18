> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Schema review: a verdict per column

Against Sabry's rule: normalise to 3NF, no column that nothing reads, production-safe migrations,
indexes that match the queries the pages actually make.

Verdicts: **kept** (with its reader or its normal-form reason), **dropped** (migration written),
**exception** (deliberate, with the reason named).

## messages

| Column | Verdict |
| --- | --- |
| `id` | kept - key. |
| `external_id` | kept - the gateway's message id; the reader is the dedupe in the webhook handler, and the unique index is what makes a retried delivery one row. |
| `group_jid` | kept - the chat the post came from; every listing traces through it. |
| `group_name` | **exception** - a snapshot of the group's name at ingest, not a reference. There is no group table to point at because whatsclaw has not told us whether it lists groups; when it does, this becomes a `groups` table and this column becomes a foreign key. Kept because the pages show the group today and a null there would be a worse lie than a snapshot. |
| `sender_jid`, `sender_phone`, `sender_name` | **exception** - same class as `group_name`: the sender as the message recorded them. A sender is not an entity this app manages (no signup, no id we own), so a `senders` table would invent a key we do not have. If matching later needs a sender profile, that is when the table earns its place. |
| `content` | kept - the post itself, read by the parser and shown in the review queue. |
| `sent_at` (Rust field `sent_unix`) | kept - when WhatsApp says the post was sent, distinct from when we stored it. Reader: ordering by the post's own time once the queue pages use it. Stored as the epoch integer the webhook carries rather than a converted timestamp, so no timezone is invented on the way in. |
| `created_at`, `updated_at` | kept - framework convention, read by every ordering. |

## offers and requests

| Column | Verdict |
| --- | --- |
| `id`, `message_id` | kept - key and the trace back to the post. |
| `reading_id` | kept - the audit link to the reading that produced the row; nullable because rows predating the seam have none. |
| `medication_name`, `quantity`, `price` / `target_price`, `expiry` | kept - the listing itself. |
| `quantity`, `expiry` as text | **exception** - deliberate, and named: the posts say "20 علبه" and "4/27", and normalising those into a number plus a unit enum is a parsing decision that must be reversible when the model misreads a post. The raw text is what the reviewer checks against the message. |
| `status` | kept - the lifecycle the review queue moves a row through. |
| `confidence` | kept - how sure the reader was; the queue sorts and filters on it. |
| `group_jid`, `sender_phone` | **not there at all** - the classic 3NF question, answered: both already live on `messages`, which the row points at through `message_id`. Keeping copies meant two sources that could disagree after any correction to the message, and no reader needed the copy - the pages read the group and sender from the message. |

## matches

| Column | Verdict |
| --- | --- |
| `id`, `offer_id`, `request_id` | kept - key and the pair; the unique index on the pair is what makes re-running the matcher idempotent. |
| `score` | kept - the engine's confidence, sorted on. |
| `status`, `reviewed_at`, `notes` | kept - the review state and its audit trail. |

## message_readings

Every column is **kept**, and the duplication of the read fields (kind, medication, quantity, price,
expiry, confidence) against the offer row is deliberate: this table is the audit record of what a
reader said at a point in time, and an audit record that normalises away its own evidence is not an
audit record. `raw_output` is the model's exact reply before validation, and `error` is why a read
fell back.

## listings

Still present as the read model the reference page uses. It is a duplicate of offers and requests
by design, temporarily; it goes in one migration with its model and handler when the frontend reads
offers and requests, and nothing new may read it before then.

## Indexes: what the queries actually are

| Index | Verdict |
| --- | --- |
| `messages.external_id` unique | kept - the dedupe path, and the only lookup the webhook makes. |
| `messages(group_jid, created_at)` | kept - the raw-messages page filters by group and orders by time. |
| `offers(status, created_at)`, `requests(status, created_at)` | kept - the review queue lists by status, newest first. |
| `matches(offer_id, request_id)` unique | kept - idempotent matching. |
| `matches(status, score)` | kept - the queue orders by score within a status. |
| `message_readings(message_id, created_at)` | kept - the reviewer's "show me the readings for this post". |

## Production safety

- Every migration is additive or an explicit drop: no `NOT NULL` column is added without a default
  to a table that may already hold rows, and `reading_id` is nullable for exactly that reason.
- Migrations run inside a transaction on PostgreSQL, so a failed one leaves no partial schema.
- The history is clean: every table's migration is the shape the table should have had from the
  start, so a fresh database and an existing one end at the same schema without a pile of
  follow-up migrations. Sabry's rule - always edit the migration that owns the table, never add a
  corrective one - is why the drops and the reading link live in the create-table files.
- Nothing depends on the dev box: SQLite is the local convenience, the shipped Cargo feature set
  carries both `database-postgres` and `database-sqlite`, and the production path is Postgres with
  the same migrations.

## What I deliberately kept that a stricter review would question

- `group_name`, `sender_*` as snapshots on the message (above) - waiting on whatsclaw's group
  contract rather than inventing keys. `session_key` did not survive the same test and is gone.
- `quantity` and `expiry` as text (above) - reversibility over tidiness while the reader is a model.
- The read fields duplicated in `message_readings` (above) - an audit record keeps its evidence.
- `listings` - a named, temporary duplicate with a scheduled removal, not an oversight.
