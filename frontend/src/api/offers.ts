import { pageOf, toOffer, toRequest } from './offer-adapters'
import { contract } from './contract'
import type { ApiResponse, PaginationParams } from '@/schema/api'
import type { Offer, Request } from '@/schema/offer-request'
import type { OfferStatus, RequestStatus, StatusFilter } from '@/lib/status'

/**
 * Fetch a page of offers through the contract
 */
export async function getOffers(
  params: PaginationParams & { status?: StatusFilter<OfferStatus> } = {},
): Promise<ApiResponse<Offer[]>> {
  const { limit = 20, offset = 0, status } = params
  const page = await contract().offers.list({ ...pageOf(params), status })

  return {
    success: true,
    data: page.data.map((row) => ({ ...toOffer(row), groups: row.groups })),
    error: null,
    meta: { total: page.total, limit, offset },
    unreadable: page.unreadable,
  }
}

/**
 * Fetch a page of requests through the contract
 */
export async function getRequests(
  params: PaginationParams & { status?: StatusFilter<RequestStatus> } = {},
): Promise<ApiResponse<Request[]>> {
  const { limit = 20, offset = 0, status } = params
  const page = await contract().requests.list({ ...pageOf(params), status })

  return {
    success: true,
    data: page.data.map((row) => ({ ...toRequest(row), groups: row.groups })),
    error: null,
    meta: { total: page.total, limit, offset },
    unreadable: page.unreadable,
  }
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
