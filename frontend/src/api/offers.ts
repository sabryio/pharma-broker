import { pageOf, toOffer, toRequest } from './offer-adapters'
import { contractClient } from './contract'
import type { ApiResponse, PaginationParams } from '@/schema/api'
import type { Offer, Stats, Request } from '@/schema/offer-request'

/**
 * Fetch a page of offers through the contract
 */
export async function getOffers(
  params: PaginationParams = {},
): Promise<ApiResponse<Offer[]>> {
  const { limit = 20, offset = 0 } = params
  const page = await contractClient.offers.list(pageOf(params))

  return {
    success: true,
    data: page.data.map(toOffer),
    error: null,
    meta: { total: page.total, limit, offset },
  }
}

/**
 * Fetch a page of requests through the contract
 */
export async function getRequests(
  params: PaginationParams = {},
): Promise<ApiResponse<Request[]>> {
  const { limit = 20, offset = 0 } = params
  const page = await contractClient.requests.list(pageOf(params))

  return {
    success: true,
    data: page.data.map(toRequest),
    error: null,
    meta: { total: page.total, limit, offset },
  }
}

/**
 * The dashboard's counters. Not on the contract yet: the stats procedure belongs to the matching
 * module, which counts offers, requests, matches and processed messages in one query.
 */
export async function getStats(): Promise<Stats> {
  throw new Error('stats are not on the contract yet: waiting on the matching module')
}

// ============================================================================
// Reclassification API
// ============================================================================

export type ItemType = 'offer' | 'request'

export interface ReclassifyRequest {
  sourceId: string
  sourceType: ItemType
  targetType: ItemType
  reclassifiedBy: string
  notes?: string
}

export interface ReclassifyResponse {
  success: boolean
  sourceId: string
  newId: string
  newType: ItemType
  message: string
}

export interface ItemSummary {
  id: string
  itemType: ItemType
  medication: string
  medicationRaw: string
  quantity: string | null
  price: string | null
  status: string
  createdAt: string
}

/**
 * Move a row between offers and requests. The procedure and its handler are part of the offers
 * module still to be written; until then this reports that instead of pretending to have done it.
 */
export async function reclassifyItem(
  request: ReclassifyRequest,
): Promise<ReclassifyResponse> {
  throw new Error(
    `reclassify is not on the contract yet: ${request.sourceType} ${request.sourceId} -> ${request.targetType}`,
  )
}

/**
 * Read one row by kind and id. Same module, same reason.
 */
export async function getItem(itemType: ItemType, id: string): Promise<ItemSummary> {
  throw new Error(`item lookup is not on the contract yet: ${itemType} ${id}`)
}

// ============================================================================
// Re-parse API
// ============================================================================

export interface ReparseRequest {
  itemId: string
  itemType: ItemType
  reparsedBy: string
  hint?: string
  /** Correction feedback explaining what the AI got wrong */
  correction?: string
}

export interface ReparseResponse {
  success: boolean
  itemId: string
  itemType: ItemType
  previousMedication: string
  newMedication: string
  aiConfidence: number
  message: string
}

/**
 * Ask the reader to read one message again with a hint. Needs the re-parse procedure on the
 * contract, which reuses the AI seam that already exists server-side.
 */
export async function reparseItem(
  request: ReparseRequest,
): Promise<ReparseResponse> {
  throw new Error(
    `re-parse is not on the contract yet: ${request.itemType} ${request.itemId}`,
  )
}
