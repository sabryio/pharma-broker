import { contract } from './contract'

/** One side of a pairing as the server answers it: what a shop offered, or what it asked for. */
export interface MatchSide {
  id: number
  medicationName: string
  quantity: string | null
  price: string | null
  status: string
}

export type MatchStatus = 'pending' | 'confirmed' | 'rejected'

/** A pairing the matcher proposed, with both sides, because that is what the reviewer judges. */
export interface Match {
  id: number
  score: number
  status: MatchStatus
  notes: string | null
  reviewedAt: string | null
  createdAt: string
  offer: MatchSide | null
  request: MatchSide | null
}

export interface MatchPage {
  matches: Match[]
  total: number
  currentPage: number
  lastPage: number
}

/** What the matcher answers: how many pairs this run added, which a second run makes zero. */
export interface MatchRunResult {
  added: number
}

export async function getMatches(
  params: { page?: number; perPage?: number; status?: MatchStatus | 'all' } = {},
): Promise<MatchPage> {
  const { page = 1, perPage = 20, status = 'all' } = params
  const result = await contract().matches.list({ page, per_page: perPage, status })

  return {
    total: result.total,
    currentPage: result.current_page,
    lastPage: result.last_page,
    matches: result.data.map((row) => ({
      id: row.id,
      score: row.score,
      status: row.status,
      notes: row.notes ?? null,
      reviewedAt: row.reviewed_at ?? null,
      createdAt: row.created_at,
      offer: row.offer
        ? {
            id: row.offer.id,
            medicationName: row.offer.medication_name,
            quantity: row.offer.quantity ?? null,
            price: row.offer.price ?? null,
            status: row.offer.status,
          }
        : null,
      request: row.request
        ? {
            id: row.request.id,
            medicationName: row.request.medication_name,
            quantity: row.request.quantity ?? null,
            price: row.request.target_price ?? null,
            status: row.request.status,
          }
        : null,
    })),
  }
}

/** Pair the offers and requests already read. Answers how many pairs it added. */
export async function runMatcher(): Promise<MatchRunResult> {
  return contract().matches.run()
}

/** Confirm or reject a pairing, with the reviewer's note when they wrote one. */
export async function reviewMatch(
  id: number,
  status: MatchStatus,
  notes?: string,
): Promise<{ id: number; status: MatchStatus; reviewedAt: string | null }> {
  const result = await contract().matches.review({ match: id, status, notes })

  return { id: result.id, status: result.status, reviewedAt: result.reviewed_at ?? null }
}
