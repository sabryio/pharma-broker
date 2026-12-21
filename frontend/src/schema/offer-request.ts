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
 *
 * `null` here means the server does not send that fact, and it is the only honest way to say so: a
 * default filled in to satisfy the type ("Normal" for a row whose urgency nobody computed, `0` for a
 * match count nobody counted) is indistinguishable at the point of use from a value that was worked
 * out, and it survives until a column renders it. The day an Urgent column comes back, every row
 * reading Normal is a lie the adapter told months earlier. So the fields the server does not send are
 * nullable, and nothing here has a plausible-looking default.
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
  /** No participant column on the server's row yet: `null` until it exists. */
  participant_id: string | null
  /** No group column on the server's row yet; the groups a post was seen in arrive as `groups`. */
  group_id: string | null
  /** Every group the post was seen in, read from the copies that point back at it. */
  groups?: string[]
  medication: string
  form: string | null
  concentration: string | null
  /** How many the post stated, in the word it used, and the sentence it came from. */
  quantity: string | null
  unit: string | null
  quantity_text: string | null
  /** Who read it: `model`, or `fallback` when no model was configured or answered. */
  reading_source: string | null
  /** Nothing computes urgency: `null` means no one assessed it, which is not "Normal". */
  urgency_level: UrgencyLevel | null
  expiry_info: string | null
  master_medication_id: string | null
  /** Nothing says whether a person curated this row's spelling: `null`, not `false`. */
  medication_curated: boolean | null
  /** Nothing counts matches per row: `null` means uncounted, which is not zero. */
  confirmed_match_count: number | null
  /** The server's name for the confidence column, kept under the page's name. */
  ai_confidence: OfferRow['confidence']
}

export type Request = Pick<RequestRow, 'created_at' | 'updated_at' | 'status'> & {
  id: string
  raw_message_id: string
  /** No participant column on the server's row yet: `null` until it exists. */
  participant_id: string | null
  /** No group column on the server's row yet; the groups a post was seen in arrive as `groups`. */
  group_id: string | null
  /** Every group the post was seen in, read from the copies that point back at it. */
  groups?: string[]
  medication: string
  form: string | null
  concentration: string | null
  /** How many the post stated, in the word it used, and the sentence it came from. */
  quantity: string | null
  unit: string | null
  quantity_text: string | null
  /** Who read it: `model`, or `fallback` when no model was configured or answered. */
  reading_source: string | null
  /** Nothing computes urgency: `null` means no one assessed it, which is not "Normal". */
  urgency_level: UrgencyLevel | null
  expiry_requirement: string | null
  master_medication_id: string | null
  /** Nothing says whether a person curated this row's spelling: `null`, not `false`. */
  medication_curated: boolean | null
  /** Nothing counts matches per row: `null` means uncounted, which is not zero. */
  confirmed_match_count: number | null
  /** The server's name for the confidence column, kept under the page's name. */
  ai_confidence: RequestRow['confidence']
}

/** The page's status words for a request are the same list as an offer's. */
export type RequestStatus = OfferStatus
