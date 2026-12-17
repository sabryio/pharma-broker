import { z } from 'zod'

import type { Offer as OfferRow, Request as RequestRow } from '@contract/contract'

/**
 * The shape the offers and requests pages render. It is a view model, not the wire shape: the
 * contract's `Offer` and `Request` are what the server answers, and this is what the table needs -
 * ids as strings for React keys, the page's own status vocabulary, and the columns the table shows
 * even when the server has nothing to put in them yet.
 *
 * The fields the two shapes share are derived from the contract types rather than written again, so
 * a column the server renames is a type error here instead of a blank cell on the page.
 */

// The page's status words, mapped from the server's in api/offer-adapters.ts. They are not the
// server's enum: the server says `active`, the table says `Active`.
export const OfferStatusSchema = z.enum(['Active', 'Matched', 'Expired', 'Cancelled', 'Fulfilled'])

export type OfferStatus = z.infer<typeof OfferStatusSchema>

export const UrgencyLevelSchema = z.enum([
  'Normal',
  'Soon',
  'Urgent',
  'Critical',
  'normal',
  'soon',
  'urgent',
  'critical',
])

export type UrgencyLevel = z.infer<typeof UrgencyLevelSchema>

/** Normalise an urgency level to lowercase, which is what the sort and the badge read. */
export function normalizeUrgencyLevel(level: UrgencyLevel): string {
  return level.toLowerCase()
}

/** The urgency level as a person reads it. */
export function urgencyLevelDisplay(level: UrgencyLevel): string {
  const normalized = normalizeUrgencyLevel(level)

  return normalized.charAt(0).toUpperCase() + normalized.slice(1)
}

export type Offer = Pick<OfferRow, 'created_at' | 'updated_at' | 'status'> & {
  id: string
  raw_message_id: string
  participant_id: string
  group_id: string
  /** Every group the post was seen in, read from the copies that point back at it. */
  groups?: string[]
  medication: string
  form: string | null
  concentration: string | null
  urgency_level: UrgencyLevel
  expiry_info: string | null
  master_medication_id: string | null
  medication_curated: boolean
  confirmed_match_count: number
  /** The server's name for the confidence column, kept under the page's name. */
  ai_confidence: OfferRow['confidence']
}

export type Request = Pick<RequestRow, 'created_at' | 'updated_at' | 'status'> & {
  id: string
  raw_message_id: string
  participant_id: string
  group_id: string
  /** Every group the post was seen in, read from the copies that point back at it. */
  groups?: string[]
  medication: string
  form: string | null
  concentration: string | null
  urgency_level: UrgencyLevel
  expiry_requirement: string | null
  master_medication_id: string | null
  medication_curated: boolean
  confirmed_match_count: number
  /** The server's name for the confidence column, kept under the page's name. */
  ai_confidence: RequestRow['confidence']
}

/** The page's status words for a request are the same list as an offer's. */
export type RequestStatus = OfferStatus
