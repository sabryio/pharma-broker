import type { MatchReviewResult, MatchRow } from '@contract/contract'

import { contract } from './contract'

/**
 * The matches the server answers, as the server names them. No parallel interface: the contract owns
 * the shape, and the page reads `row.offer.medication_name` rather than a renamed copy of it.
 */
export type Match = MatchRow

export type MatchStatus = MatchRow['status']

/** One page of pairings and where it sits, so the page's pager reads the server's own count. */
export interface MatchPage {
  matches: MatchRow[]
  /**
   * Ids of pairings the server could not read. Empty is normal; a number here means the page has to
   * say so, because a list that quietly returns nine of ten is the same lie as one that returns none.
   */
  unreadable: number[]
  /**
   * A pairing whose offer or request could not be read is still shown, with that side absent. These
   * are the ids, so the page can say which side is missing rather than calling it gone.
   */
  sidesUnreadable: { offers: number[]; requests: number[] }
  total: number
  currentPage: number
  lastPage: number
}

export async function getMatches(
  params: { page?: number; perPage?: number; status?: MatchStatus | 'all' } = {},
): Promise<MatchPage> {
  const { page = 1, perPage = 20, status = 'all' } = params
  const result = await contract().matches.list({ page, per_page: perPage, status })

  return {
    matches: result.data,
    unreadable: result.unreadable,
    sidesUnreadable: result.sides_unreadable,
    total: result.total,
    currentPage: result.current_page,
    lastPage: result.last_page,
  }
}

/**
 * Ask the model to pair the open posts. Answers how many pairs it added, how many it offered, and how
 * many it never offered because the shop's dictionary says the two sides are different medications.
 */
export interface MatchRunResult {
  added: number
  considered: number
  failed: number
  refused?: number
  refusals?: { offer_id: number; request_id: number; reason: string }[]
}

export async function runMatcher(): Promise<MatchRunResult> {
  return contract().matches.run()
}

/** Confirm or reject a pairing, with the reviewer's note when they wrote one. */
export async function reviewMatch(
  id: number,
  status: MatchStatus,
  notes?: string,
  agreedPrice?: string,
): Promise<MatchReviewResult> {
  return contract().matches.review({ match: id, status, notes, agreed_price: agreedPrice })
}
