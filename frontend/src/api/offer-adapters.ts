import type { Offer as OfferRow, Request as RequestRow } from '@contract/contract'
import type { PaginationParams } from '@/schema/api'
import type { Offer, Request } from '@/schema/offer-request'

/**
 * The rows the rewrite's API answers with are leaner than the shape the pages render: there is no
 * participant, group or urgency column yet, and matches are counted by the matching module that is
 * still to be written. Those fields are filled with honest empties here, in one place, instead of
 * being spread through the components.
 */
const NIL_UUID = '00000000-0000-0000-0000-000000000000'

export function toOfferStatus(status: OfferRow['status']): Offer['status'] {
  switch (status) {
    case 'active':
      return 'Active'
    case 'matched':
      return 'Matched'
    case 'expired':
      return 'Expired'
    case 'withdrawn':
      return 'Cancelled'
  }
}

export function toRequestStatus(status: RequestRow['status']): Request['status'] {
  switch (status) {
    case 'active':
      return 'Active'
    case 'matched':
      return 'Matched'
    case 'fulfilled':
      return 'Fulfilled'
    case 'withdrawn':
      return 'Cancelled'
  }
}

export function toOffer(row: OfferRow): Offer {
  return {
    id: String(row.id),
    raw_message_id: String(row.message_id),
    participant_id: NIL_UUID,
    group_id: NIL_UUID,
    medication: row.medication_name,
    form: null,
    concentration: null,
    status: toOfferStatus(row.status),
    urgency_level: 'Normal',
    expiry_info: row.expiry ?? null,
    ai_confidence: row.confidence,
    master_medication_id: null,
    medication_curated: false,
    confirmed_match_count: 0,
    created_at: row.created_at,
    updated_at: row.updated_at,
  }
}

export function toRequest(row: RequestRow): Request {
  return {
    id: String(row.id),
    raw_message_id: String(row.message_id),
    participant_id: NIL_UUID,
    group_id: NIL_UUID,
    medication: row.medication_name,
    form: null,
    concentration: null,
    urgency_level: 'Normal',
    expiry_requirement: null,
    ai_confidence: row.confidence,
    status: toRequestStatus(row.status),
    master_medication_id: null,
    medication_curated: false,
    confirmed_match_count: 0,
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
