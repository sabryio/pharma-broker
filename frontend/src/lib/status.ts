import type { Offer, Request } from '@contract/contract'

/**
 * The status vocabulary of a list: what the server can answer, and the word a person reads.
 *
 * One list, in one place. The chips a screen offers come from here and the badge in a row reads its
 * label from here, so a chip cannot name a status the rows never show - the drift that made the
 * requests page offer "Open" and "Fulfilled" over rows that all said "Active".
 */

export type OfferStatus = Offer['status']
export type RequestStatus = Request['status']

export type StatusFilter<Status extends string> = 'all' | Status

export interface StatusChoice<Status extends string> {
  value: StatusFilter<Status>
  label: string
}

/** The statuses an offer can be in, in the order the screen offers them. */
export const OFFER_STATUSES: OfferStatus[] = ['active', 'matched', 'expired', 'withdrawn']

/** The statuses a request can be in. A request is never `expired`; an offer is never `fulfilled`. */
export const REQUEST_STATUSES: RequestStatus[] = ['active', 'matched', 'fulfilled', 'withdrawn']

/**
 * The chips a screen offers: one per status, and nothing else.
 *
 * "All" is deliberately not one of them. It is not a status, and sitting beside Active and Matched as
 * a peer it read as though it were - at this size "All" even renders as "AI", which in this app is a
 * word that means something else entirely. Clearing the filter is its own control, to the left of the
 * row, and the row says which scope it is in when nothing is chosen.
 */
function choices<Status extends string>(statuses: Status[]): StatusChoice<Status>[] {
  return statuses.map((status) => ({ value: status, label: statusLabel(status) }))
}

export const OFFER_FILTERS = choices(OFFER_STATUSES)
export const REQUEST_FILTERS = choices(REQUEST_STATUSES)

/**
 * The word for a status. The server's code word never reaches the screen as-is: `active` reads
 * "Active", and a status this file has not been taught (a match's `pending`, say) is still
 * capitalised rather than printed raw.
 */
export function statusLabel(status: string): string {
  if (status.length === 0) {
    return status
  }

  return status.charAt(0).toUpperCase() + status.slice(1)
}
