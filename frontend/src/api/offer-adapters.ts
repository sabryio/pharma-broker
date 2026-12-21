import type { Offer as OfferRow, Request as RequestRow } from '@contract/contract'
import type { PaginationParams } from '@/schema/api'
import type { Offer, Request } from '@/schema/offer-request'

/**
 * The rows the rewrite's API answers with are leaner than the shape the pages render: there is no
 * participant, group or urgency column, and no per-row match count. Those fields are `null` here, in
 * one place, instead of being spread through the components.
 *
 * They used to be filled in - a nil UUID for the two ids, `'Normal'` for every row's urgency, `0` for
 * the match count, `false` for curated - and that is the wrong kind of empty. Nothing renders any of
 * them today, which is exactly why a default survives: the day an Urgent column returns, every row
 * reads Normal because a constant said so, and the value looks computed. `null` says what is true,
 * that the server does not send it.
 *
 * What the server does send is carried through: a strength and an expiry it stated are not dropped
 * into a null that means "not stated".
 */

export function toOffer(row: OfferRow): Offer {
  return {
    id: String(row.id),
    raw_message_id: String(row.message_id),
    participant_id: null,
    group_id: null,
    medication: row.medication_name,
    form: null,
    concentration: row.concentration ?? null,
    quantity: row.quantity ?? null,
    unit: row.unit ?? null,
    quantity_text: row.quantity_text ?? null,
    reading_source: row.reading_source ?? null,
    status: row.status,
    urgency_level: null,
    expiry_info: row.expiry ?? null,
    ai_confidence: row.confidence,
    master_medication_id: null,
    medication_curated: null,
    confirmed_match_count: null,
    created_at: row.created_at,
    updated_at: row.updated_at,
  }
}

export function toRequest(row: RequestRow): Request {
  return {
    id: String(row.id),
    raw_message_id: String(row.message_id),
    participant_id: null,
    group_id: null,
    medication: row.medication_name,
    form: null,
    concentration: row.concentration ?? null,
    quantity: row.quantity ?? null,
    unit: row.unit ?? null,
    quantity_text: row.quantity_text ?? null,
    reading_source: row.reading_source ?? null,
    urgency_level: null,
    expiry_requirement: row.expiry ?? null,
    ai_confidence: row.confidence,
    status: row.status,
    master_medication_id: null,
    medication_curated: null,
    confirmed_match_count: null,
    created_at: row.created_at,
    updated_at: row.updated_at,
  }
}

/** The pages ask for a limit and an offset; the API pages by page number. */
export function pageOf({ limit = 20, offset = 0 }: PaginationParams): {
  page: number
  per_page: number
} {
  const perPage = Math.max(1, limit)

  return { page: Math.floor(offset / perPage) + 1, per_page: perPage }
}
