import { oc } from '@orpc/contract'
import { openapi } from '@orpc/openapi'
import { z } from 'zod'

/**
 * The single definition of the API the Rust server implements and the React app calls.
 * Every path here is a route in server/src/routes/api.rs; src/check-against-server.ts proves
 * the running server still matches these schemas.
 */

/** The envelope every list route answers with: one page of rows and how many rows there are. */
/**
 * A listed post also says which groups it was seen in. It is not a column: the copies that arrived in
 * other groups are messages pointing back at the post, so the server reads the groups from them.
 */
export const SeenInGroups = z.object({ groups: z.array(z.string()) })

export const Paginated = <Item extends z.ZodTypeAny>(item: Item) =>
  z.object({
    data: z.array(item),
    total: z.number().int(),
    per_page: z.number().int(),
    current_page: z.number().int(),
    last_page: z.number().int(),
  })

/** What marking a medication as a priority sends. The form validates with this schema, not a copy. */
export const PriorityMedicationInput = z.object({
  master_medication_id: z.number().int().positive('Choose a medication'),
  // Absent means it was always a priority, which the row then says rather than inventing a start date.
  active_from: z.string().optional(),
})

/** A medication as the shop names it. The create and rename forms validate with this schema. */
export const MasterMedicationInput = z.object({
  name: z.string().min(1, 'Give the medication a name'),
  // The form it comes in - tablets, capsules - when the shop wants to say.
  form: z.string().optional(),
})

/** A spelling a medication arrives as. The alias form validates with this schema. */
export const MedicationAliasInput = z.object({
  alias: z.string().min(1, 'Write the spelling this medication arrives as'),
  master_medication_id: z.number().int().positive(),
})

/** What reviewing a match sends. The review form validates with the same schema the route declares. */
export const MatchReviewInput = z.object({
  status: z.enum(['pending', 'confirmed', 'rejected']),
  // The reviewer's words, when they wrote any. A note is for the record, never required.
  notes: z.string().max(500, 'A note can be at most 500 characters').optional(),
  // What was agreed with the person the pharmacist spoke to. Empty is a real answer: no price agreed
  // yet, which is not the same thing as zero.
  agreed_price: z.string().optional(),
})

/** One line of what a sync found, per group. Only a rename carries words. */
export const GroupSyncChange = z.object({
  kind: z.enum(['renamed', 'unchanged', 'name_unknown', 'not_read_yet', 'not_on_session']),
  jid: z.string(),
  from: z.string().nullish(),
  to: z.string().nullish(),
})

/**
 * What the gateway says about the groups on the session, and what changed.
 *
 * `participant_count` is a count and never a roster: the gateway does not return the members, so a
 * screen must not offer a column where one would go. A group with no `subject` is one the gateway has
 * no name for, which is not the same as a group called the empty string.
 */
export const GroupSyncResult = z.object({
  asked: z.boolean(),
  reason: z.string().optional(),
  on_session: z.number().int().optional(),
  renamed: z.number().int().optional(),
  unchanged: z.number().int().optional(),
  unknown_name: z.number().int().optional(),
  not_read_yet: z.number().int().optional(),
  not_on_session: z.number().int().optional(),
  written: z.number().int().optional(),
  changes: z.array(GroupSyncChange).optional(),
  groups: z
    .array(
      z.object({
        jid: z.string(),
        subject: z.string().nullish(),
        participant_count: z.number().int().nullish(),
        kind: z.string().nullish(),
      }),
    )
    .optional(),
})

export type GroupSyncChange = z.infer<typeof GroupSyncChange>
export type GroupSyncResult = z.infer<typeof GroupSyncResult>

/** What a list route reads from its query string. `page` is 1-based. */
export const PageInput = z.object({
  page: z.number().int().min(1).optional(),
  per_page: z.number().int().min(1).max(100).optional(),
})

/** What a list of messages can be narrowed by. */
export const MessageFilter = z
  .object({
    search: z.string().optional(),
    status: z.enum(['all', 'processed', 'unprocessed', 'error']).optional(),
    from: z.string().optional(),
    to: z.string().optional(),
    sort: z.enum(['asc', 'desc']).optional(),
  })
  // Both are `yyyy-mm-dd`, so the comparison is the calendar order. An inverted range is a mistake
  // rather than an empty shop, and the server answering an empty page for it is how it reads as one.
  .refine((filter) => !filter.from || !filter.to || filter.from <= filter.to, {
    message: 'The start date is after the end date',
    path: ['from'],
  })

/** One decision a person made in this app, as the server recorded it. */
/** The dashboard's counts, every one of them computed from the tables the lists read. */
export const Stats = z.object({
  offers: z.number().int(),
  requests: z.number().int(),
  matches_pending: z.number().int(),
  matches_confirmed: z.number().int(),
  matches_rejected: z.number().int(),
  medications: z.number().int(),
  messages: z.number().int(),
  messages_unread: z.number().int(),
  // Fourteen days of offers and requests, bucketed by the calendar day in the zone the caller names.
  series: z.object({
    days: z.array(
      z.object({
        date: z.string(),
        offers: z.number().int(),
        requests: z.number().int(),
      }),
    ),
  }),
})

export const AuditEvent = z.object({
  id: z.number().int(),
  // null when the system made the decision; the screen says so rather than inventing a person.
  actor_id: z.number().int().nullable(),
  actor_name: z.string().nullable(),
  // The code the handler wrote: match.confirmed, match.rejected, match.pending.
  action: z.string(),
  subject_type: z.string(),
  subject_id: z.number().int(),
  detail: z.string().nullable(),
  created_at: z.string(),
})

export const Message = z.object({
  id: z.number().int(),
  // whatsclaw's id and WhatsApp's id: null until a send has an answer, and for a send that failed.
  external_id: z.string().nullish(),
  provider_message_id: z.string().nullish(),
  direction: z.string(),
  peer: z.string(),
  chat: z.string(),
  sender: z.string().nullish(),
  sender_number: z.string().nullish(),
  sender_jid: z.string().nullish(),
  group_name: z.string().nullish(),
  kind: z.string(),
  state: z.string().nullish(),
  body: z.string().nullish(),
  media_mime: z.string().nullish(),
  media_size_bytes: z.number().int().nullish(),
  media_file_name: z.string().nullish(),
  media_refused: z.string().nullish(),
  media_path: z.string().nullish(),
  media_bytes: z.number().int().nullish(),
  media_error: z.string().nullish(),
  send_error: z.string().nullish(),
  sent_at: z.string().nullish(),
  created_at: z.string(),
  updated_at: z.string(),
})

/** A message as the list shows it: the row plus what its readings say. */
export const MessageRow = Message.extend({
  processed: z.boolean(),
  // What this post produced, counted by the server from the offers and requests that point at it.
  offer_count: z.number().int(),
  request_count: z.number().int(),
  reading_error: z.string().nullish(),
})

export const Offer = z.object({
  id: z.number().int(),
  message_id: z.number().int(),
  medication_name: z.string(),
  concentration: z.string().nullish(),
  // What the post stated, read from the reading that produced this row. Absent stays absent: a
  // post that named no price answers null, never an empty string, so the card can tell "the shop
  // stated no price" from "the reading predates the field".
  quantity: z.string().nullish(),
  // Who read these values: the model, or the fallback reader that runs without one. Not "parsed or
  // typed" - nothing lets a person type them yet - and a value with no marker is indistinguishable
  // from one that was checked.
  reading_source: z.string().nullish(),
  unit: z.string().nullish(),
  price: z.string().nullish(),
  expiry: z.string().nullish(),
  // The words in the post each value was taken from, so a wrong value can be traced to the sentence
  // it came from rather than argued about.
  quantity_text: z.string().nullish(),
  unit_text: z.string().nullish(),
  price_text: z.string().nullish(),
  expiry_text: z.string().nullish(),
  status: z.enum(['active', 'matched', 'expired', 'withdrawn']),
  reading_id: z.number().int().nullish(),
  confidence: z.number().int().min(0).max(100),
  created_at: z.string(),
  updated_at: z.string(),
})

export const Request = z.object({
  id: z.number().int(),
  message_id: z.number().int(),
  medication_name: z.string(),
  concentration: z.string().nullish(),
  // What the post stated, read from the reading that produced this row. Absent stays absent: a
  // post that named no price answers null, never an empty string, so the card can tell "the shop
  // stated no price" from "the reading predates the field".
  quantity: z.string().nullish(),
  // Who read these values: the model, or the fallback reader that runs without one. Not "parsed or
  // typed" - nothing lets a person type them yet - and a value with no marker is indistinguishable
  // from one that was checked.
  reading_source: z.string().nullish(),
  unit: z.string().nullish(),
  price: z.string().nullish(),
  expiry: z.string().nullish(),
  // The words in the post each value was taken from, so a wrong value can be traced to the sentence
  // it came from rather than argued about.
  quantity_text: z.string().nullish(),
  unit_text: z.string().nullish(),
  price_text: z.string().nullish(),
  expiry_text: z.string().nullish(),
  status: z.enum(['active', 'matched', 'fulfilled', 'withdrawn']),
  reading_id: z.number().int().nullish(),
  confidence: z.number().int().min(0).max(100),
  created_at: z.string(),
  updated_at: z.string(),
})

/** What the send screen posts, and what the row says afterwards. */
export const SendInput = z.object({
  to: z.string().min(1, 'Choose who this goes to'),
  // WhatsApp refuses anything longer, so the limit is the server's rule as much as the screen's.
  text: z.string().min(1, 'Write the message first').max(4096, 'A WhatsApp message can be at most 4096 characters'),
  idempotency_key: z.string().min(1).optional(),
})

export const SendResult = z.object({
  id: z.number().int(),
  whatsclaw_id: z.string().nullish(),
  message_id: z.string().nullish(),
  state: z.string(),
  duplicate: z.boolean(),
  error_code: z.string().nullish(),
  detail: z.string().nullish(),
})

/** One message, named by its id. */
export const MessageId = z.object({ message: z.coerce.number().int().positive() })

/** A row being moved to the other side of the market. The actor is the session, never the body. */
export const ReclassifyInput = z.object({ id: z.coerce.number().int().positive() })

/** What a move answers: the new row, and what the move removed. */
export const ReclassifyResult = z.object({
  moved: z.boolean(),
  kind: z.enum(['offer', 'request']),
  id: z.number().int(),
  matches_removed: z.number().int(),
})

/** What became of each id in a bulk call: the ones that worked and the ones that did not. */
export const BulkOutcome = z.object({
  succeeded: z.array(z.string()),
  failed: z.array(z.object({ id: z.string(), error: z.string() })),
})

export const BulkInput = z.object({ ids: z.array(z.number().int().positive()) })

/** What the server can honestly say about the reader. */
export const AiHealth = z.object({
  state: z.enum(['no_model', 'failing', 'idle', 'answering']),
  configured: z.boolean(),
  queue: z.object({ pending: z.number().int(), stalled: z.boolean() }),
  model: z.string(),
  prompt_version: z.string(),
  last_attempt: z
    .object({
      source: z.string().nullish(),
      model: z.string().nullish(),
      medication_name: z.string().nullish(),
      error: z.string().nullish(),
      created_at: z.string().nullish(),
    })
    .nullish(),
  last_success: z
    .object({
      source: z.string().nullish(),
      model: z.string().nullish(),
      medication_name: z.string().nullish(),
      error: z.string().nullish(),
      created_at: z.string().nullish(),
    })
    .nullish(),
})

export const Participant = z.object({
  id: z.number().int(),
  jid: z.string(),
  number: z.string().nullish(),
  name: z.string().nullish(),
  created_at: z.string(),
  updated_at: z.string(),
})

export const Chat = z.object({
  id: z.number().int(),
  jid: z.string(),
  kind: z.string(),
  name: z.string().nullish(),
  created_at: z.string(),
  updated_at: z.string(),
})

export const MasterMedication = z.object({
  id: z.number().int(),
  name: z.string(),
  form: z.string().nullish(),
  created_at: z.string(),
  updated_at: z.string(),
})

export const MedicationAlias = z.object({
  id: z.number().int(),
  alias: z.string(),
  master_medication_id: z.number().int(),
  created_at: z.string(),
  updated_at: z.string(),
})

/** A pairing the matcher proposed, with the two sides the reviewer judges it on. */
export const MatchRow = z.object({
  id: z.number().int(),
  offer_id: z.number().int(),
  request_id: z.number().int(),
  reason: z.string().nullish(),
  agreed_price: z.string().nullish(),
  status: z.enum(['pending', 'confirmed', 'rejected']),
  reviewed_at: z.string().nullish(),
  notes: z.string().nullish(),
  // What the model was shown and what it answered, kept with the pairing it produced. Nullish because
  // a pairing made before this record existed has neither, and a screen must be able to say so rather
  // than print an empty box where the question was.
  asked: z.string().nullish(),
  answer: z.string().nullish(),
  model: z.string().nullish(),
  prompt_version: z.string().nullish(),
  created_at: z.string(),
  updated_at: z.string(),
  offer: Offer.nullish(),
  request: Request.nullish(),
})

/** A medication this shop prioritises. `active_from` absent means it always was one. */
export const PriorityMedication = z.object({
  id: z.number().int(),
  master_medication_id: z.number().int(),
  active_from: z.string().nullish(),
  created_at: z.string(),
  updated_at: z.string(),
  // Absent when the medication this priority names could not be read: the row still says which
  // medication it points at through `master_medication_id`, so it is shown rather than dropped or
  // printed with a blank name.
  name: z.string().nullish(),
  form: z.string().nullish(),
})

/** What a review answers: the row's new state, and the time the database wrote it. */
export const MatchReviewResult = z.object({
  id: z.number().int(),
  status: z.enum(['pending', 'confirmed', 'rejected']),
  notes: z.string().nullish(),
  reviewed_at: z.string().nullish(),
})

/** What any list can be narrowed by: a page, and a status when the screen offers chips. */
export const ListInput = PageInput.merge(
  z.object({
    status: z.enum(['all', 'active', 'matched', 'expired', 'fulfilled', 'withdrawn']).optional(),
    // Only the posts read from one message, which is what the raw-messages screen asks for when it
    // opens one post's results. Absent narrows nothing.
    message_id: z.coerce.number().int().positive().optional(),
  }),
)

/** Which framework build the server is, so a deploy can be identified from outside. */
export const Version = z.object({ laravel: z.string() })

export const contract = {
  version: oc.meta(openapi({ method: 'GET', path: '/api/version' })).output(Version),
  ai: {
    health: oc.meta(openapi({ method: 'GET', path: '/api/ai/health' })).output(AiHealth),
  },
  medications: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/medications' }))
      .input(PageInput)
      .output(Paginated(MasterMedication).extend({ unreadable: z.array(z.number().int()) })),
    create: oc
      .meta(openapi({ method: 'POST', path: '/api/medications' }))
      .input(MasterMedicationInput)
      .output(z.object({ id: z.number().int(), name: z.string() })),
    aliases: oc
      .meta(openapi({ method: 'GET', path: '/api/medications/{master_medication}/aliases' }))
      .input(PageInput.merge(z.object({ master_medication: z.coerce.number().int().positive() })))
      .output(Paginated(MedicationAlias).extend({ unreadable: z.array(z.number().int()) })),
    rename: oc
      .meta(openapi({ method: 'PATCH', path: '/api/medications/{master_medication}' }))
      .input(MasterMedicationInput.extend({ master_medication: z.coerce.number().int().positive() }))
      .output(z.object({ id: z.number().int(), name: z.string(), form: z.string().nullish() })),
    addAlias: oc
      .meta(openapi({ method: 'POST', path: '/api/medications/aliases' }))
      .input(MedicationAliasInput)
      .output(z.object({ id: z.number().int(), alias: z.string() })),
  },
  priorityMedications: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/priority-medications' }))
      .output(
        z.object({
          data: z.array(PriorityMedication),
          total: z.number().int(),
          // Priority rows the server could not read, by id. Empty is the normal answer.
          unreadable: z.array(z.number().int()),
          // Medications a shown priority names but the server could not read, by id. The row is still
          // shown, with the medication's id where its name belongs.
          medications_unreadable: z.array(z.number().int()),
        }),
      ),
    create: oc
      .meta(openapi({ method: 'POST', path: '/api/priority-medications' }))
      .input(PriorityMedicationInput)
      .output(
        z.object({
          id: z.number().int(),
          master_medication_id: z.number().int(),
          active_from: z.string().nullish(),
        }),
      ),
    remove: oc
      .meta(openapi({ method: 'DELETE', path: '/api/priority-medications/{priority_medication}' }))
      .input(z.object({ priority_medication: z.coerce.number().int().positive() }))
      .output(z.object({ deleted: z.boolean() })),
  },
  participants: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/participants' }))
      .input(PageInput)
      .output(Paginated(Participant).extend({ unreadable: z.array(z.number().int()) })),
  },
  groups: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/groups' }))
      .input(PageInput)
      .output(Paginated(Chat).extend({ unreadable: z.array(z.number().int()) })),
    // Ask the gateway what its groups are called now. Writes only the names that changed, so a second
    // press changes nothing.
    sync: oc
      .meta(openapi({ method: 'POST', path: '/api/groups/sync' }))
      .output(GroupSyncResult),
  },
  matches: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/matches' }))
      .input(PageInput.merge(z.object({ status: z.enum(['all', 'pending', 'confirmed', 'rejected']).optional() })))
      .output(
        Paginated(MatchRow).extend({
          // Pairings the server could not read, by id. Empty is normal; a number here means the page
          // has to say so, because a list that quietly returns nine of ten is the same lie as one
          // that returns none.
          unreadable: z.array(z.number().int()),
          // A pairing whose offer or request could not be read is still shown, with that side absent.
          // These are the ids, kept apart from the pairings, so the page can say which side is missing
          // instead of calling it gone.
          sides_unreadable: z.object({
            offers: z.array(z.number().int()),
            requests: z.array(z.number().int()),
          }),
        }),
      ),
    run: oc
      .meta(openapi({ method: 'POST', path: '/api/matches/run' }))
      .output(
        z.object({
          added: z.number().int(),
          considered: z.number().int(),
          failed: z.number().int(),
          // Pairs the shop's own dictionary ruled out before the model was asked, with the two
          // medication names each time: a pair that silently never appears is worse than one refused
          // out loud.
          refused: z.number().int().optional(),
          refusals: z
            .array(
              z.object({
                offer_id: z.number().int(),
                request_id: z.number().int(),
                reason: z.string(),
              }),
            )
            .optional(),
        }),
      ),
    review: oc
      .meta(openapi({ method: 'PATCH', path: '/api/matches/{match}' }))
      .input(MatchReviewInput.extend({ match: z.coerce.number().int().positive() }))
      .output(MatchReviewResult),
  },
  messages: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/messages' }))
      .input(PageInput.merge(MessageFilter))
      .output(
        Paginated(MessageRow).extend({
          // Messages the server could not read, by id. Empty is normal; a number here means the page
          // has to say so, because a list that quietly returns nine of ten is the same lie as one
          // that returns none.
          unreadable: z.array(z.number().int()),
        }),
      ),
    failed: oc
      .meta(openapi({ method: 'GET', path: '/api/messages/failed' }))
      .output(z.array(z.string())),
    get: oc
      .meta(openapi({ method: 'GET', path: '/api/messages/{message}' }))
      .input(MessageId)
      .output(Message),
    delete: oc
      .meta(openapi({ method: 'DELETE', path: '/api/messages/{message}' }))
      .input(MessageId)
      .output(z.object({ deleted: z.boolean() })),
    reparse: oc
      .meta(openapi({ method: 'POST', path: '/api/messages/{message}/reparse' }))
      .input(MessageId)
      .output(z.object({ queued: z.boolean(), id: z.number().int() })),
    bulkDelete: oc
      .meta(openapi({ method: 'POST', path: '/api/messages/bulk/delete' }))
      .input(BulkInput)
      .output(BulkOutcome),
    bulkReparse: oc
      .meta(openapi({ method: 'POST', path: '/api/messages/bulk/reparse' }))
      .input(BulkInput)
      .output(BulkOutcome),
    send: oc.meta(openapi({ method: 'POST', path: '/api/messages/text' })).input(SendInput).output(SendResult),
  },
  offers: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/offers' }))
      .input(ListInput)
      .output(
        Paginated(Offer.and(SeenInGroups)).extend({
          // Ids the server could not decode. Empty is normal; a number here means the page says so.
          unreadable: z.array(z.number().int()),
        }),
      ),
    reclassify: oc
      .meta(openapi({ method: 'POST', path: '/api/offers/{offer}/reclassify' }))
      .input(ReclassifyInput)
      .output(ReclassifyResult),
  },
  session: {
    show: oc
      .meta(openapi({ method: 'GET', path: '/api/session' }))
      .input(z.object({}))
      // Two facts, because a reply needs both: `whatsclaw_configured` says a gateway is set up at
      // all, and `whatsclaw_status` says whether that gateway's session can send right now - the
      // gateway's own `connected`/`disconnected`/`qr_pending`, or `unreachable` when it did not
      // answer, or `unconfigured` when there is no gateway to ask.
      .output(
        z.object({
          name: z.string(),
          email: z.string(),
          whatsclaw_configured: z.boolean(),
          whatsclaw_status: z.string(),
          // Why the session dropped, in the gateway's own words, when it said. Null is a fact too.
          whatsclaw_reason: z.string().nullable(),
          // When that was, so a screen can say how old the fact is instead of implying "now".
          whatsclaw_since: z.string().nullable(),
          // `event` when the gateway told us, `probe` when asking found it out, `none` when neither.
          whatsclaw_source: z.string(),
        }),
      ),
  },
  stats: {
    get: oc
      .meta(openapi({ method: 'GET', path: '/api/stats' }))
      // The zone the chart's days are counted in. The server defaults to UTC when it is absent, which
      // is why the app always sends one: a Cairo shop's evening posts would otherwise land on
      // tomorrow's bar.
      .input(z.object({ tz: z.string().optional() }))
      .output(Stats),
  },
  auditEvents: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/audit-events' }))
      .input(z.object({}))
      .output(
        z.object({
          data: z.array(AuditEvent),
          total: z.number().int(),
          // Events the feed could not read, by id. Empty is the normal answer.
          unreadable: z.array(z.number().int()),
        }),
      ),
  },
  requests: {
    list: oc
      .meta(openapi({ method: 'GET', path: '/api/requests' }))
      .input(ListInput)
      .output(
        Paginated(Request.and(SeenInGroups)).extend({
          unreadable: z.array(z.number().int()),
        }),
      ),
    reclassify: oc
      .meta(openapi({ method: 'POST', path: '/api/requests/{request}/reclassify' }))
      .input(ReclassifyInput)
      .output(ReclassifyResult),
  },
}

export type Contract = typeof contract

/**
 * The types the app uses, inferred from the schemas above rather than written beside them. A shape
 * exists once, in this file; everything else names it.
 */
export type AuditEvent = z.infer<typeof AuditEvent>
export type Stats = z.infer<typeof Stats>
export type PriorityMedicationInput = z.infer<typeof PriorityMedicationInput>
export type MatchReviewInput = z.infer<typeof MatchReviewInput>
export type MasterMedicationInput = z.infer<typeof MasterMedicationInput>
export type MedicationAliasInput = z.infer<typeof MedicationAliasInput>
export type PageInput = z.infer<typeof PageInput>
export type ListInput = z.infer<typeof ListInput>
export type MessageFilter = z.infer<typeof MessageFilter>
export type SendInput = z.infer<typeof SendInput>
export type MessageId = z.infer<typeof MessageId>
export type BulkOutcome = z.infer<typeof BulkOutcome>
export type BulkInput = z.infer<typeof BulkInput>
export type MatchRow = z.infer<typeof MatchRow>
export type PriorityMedication = z.infer<typeof PriorityMedication>
export type MatchReviewResult = z.infer<typeof MatchReviewResult>
export type AiHealth = z.infer<typeof AiHealth>
export type Chat = z.infer<typeof Chat>
export type MasterMedication = z.infer<typeof MasterMedication>
export type MedicationAlias = z.infer<typeof MedicationAlias>
export type Message = z.infer<typeof Message>
export type Participant = z.infer<typeof Participant>
export type MessageRow = z.infer<typeof MessageRow>
export type SendResult = z.infer<typeof SendResult>
export type Offer = z.infer<typeof Offer>
export type Request = z.infer<typeof Request>
