> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# The AI parsing seam, before it is wired

The deterministic reader stays. The model sits in front of it, and every read is recorded, so a
row in the review queue can always be explained.

## The shape

```
webhook ─► messages row ─► ParseMessage job
                               │
                               ▼
                    actions::read_message::read(text)   ← the seam
                               │
              ┌────────────────┴─────────────────┐
              ▼                                  ▼
   services::pharma_parser (model)      actions::parse (deterministic)
   strict JSON, temperature 0           the reader that ships today
              └────────────────┬─────────────────┘
                               ▼
                    message_readings row  (what was read, by what, from what output)
                               │
                               ▼
                    offers / requests  (reading_id points back at it)
```

### `actions::read_message::read`

```rust
pub enum ReadingSource { Model, Fallback }

pub struct Reading {
    pub kind: ListingKind,
    pub medication_name: String,
    pub quantity: Option<String>,
    pub price: Option<Decimal>,
    pub expiry: Option<String>,
    pub confidence: u8,
    pub source: ReadingSource,
    pub model: Option<String>,
    pub prompt_version: String,
    pub raw_output: Option<String>,
    pub error: Option<String>,
}
```

`read` always answers with a `Reading` when anything understood the post, and `None` only when both
the model and the fallback found neither an offer nor a request. It never fails the job: a model
timeout, a 500, invalid JSON, or a reply that fails validation all fall through to the deterministic
reader, with the reason carried in `error` so the record says the model was tried and why it did not
answer. A message that neither can read is still a `messages` row with a reading row marked unread,
so it is visible rather than dropped.

### `services::pharma_parser`

- Posts the message text to the configured OpenAI-compatible endpoint (`AI_BASE_URL`, `AI_MODEL`,
  `AI_API_KEY`, `AI_TIMEOUT`), temperature 0, asking for one JSON object with the fields above.
- Uses the framework's HTTP client with its documented retries and timeout, so a slow model cannot
  hold the queue.
- Validates what comes back before trusting it: kind is offer or request, medication name is not
  empty, price is not negative, quantity and expiry are short strings. Anything else is a failed
  read, not a row.
- With no `AI_BASE_URL` set the service reports itself unavailable and the seam goes straight to the
  fallback, so the app runs with no model configured.

### `message_readings` (new table, added when this is wired)

| column | why |
| --- | --- |
| `message_id` | the post that was read, foreign, cascade |
| `source` | `model` or `fallback` |
| `model`, `prompt_version` | what produced the answer, so an answer can be reproduced or explained |
| `raw_output` | the model's exact reply, before validation, nullable on fallback |
| `kind`, `medication_name`, `quantity`, `price`, `expiry`, `confidence` | what was read |
| `error` | why the model did not answer, when it did not |
| timestamps | when the read happened |

`offers` and `requests` gain `reading_id`, so the row a reviewer sees points at the reading that
produced it, and the reading points at the model output. Nothing is overwritten: re-reading a
message writes a second reading, and the offer keeps the one it was created from.

## Why this is reproducible

Same message text, same `AI_MODEL`, same `AI_PROMPT_VERSION`, temperature 0, and the raw reply
stored verbatim. If the same message ever reads differently, both readings exist with their
timestamps, the model names and the exact outputs, so the difference is inspectable rather than
mysterious. A `readings:replay {id}` console command re-runs a reading and records a new one; it
never rewrites the old.

## What it changes in the slice

`ParseMessage` stops writing `listings` and writes a reading, then an offer or a request from it.
`listings` stays in place until the frontend moves to offers and requests, then it is removed in one
place with its migration and its handler.

## Tests this needs

- valid model reply → one reading with `source = model`, the raw output stored, one offer created.
- model returns invalid JSON → one reading with `source = fallback` and an `error`, the offer still
  created from the deterministic read.
- model times out → same as above, and the job still succeeds.
- a post with no intent → a reading marked unread, no offer, the message kept.
- re-reading the same message → two readings, one offer, the offer still pointing at the first.
