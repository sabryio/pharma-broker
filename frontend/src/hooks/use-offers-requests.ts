import { useQuery, keepPreviousData } from '@tanstack/react-query'
import { getOffers, getRequests } from '@/api/offers'
import type { PaginationParams } from '@/schema/api'
import type { OfferStatus, RequestStatus, StatusFilter } from '@/lib/status'

/**
 * Hook to fetch paginated offers with React Query
 */
export function useOffers(
  params: PaginationParams & { status?: StatusFilter<OfferStatus> } = {},
) {
  const { limit = 20, offset = 0, status } = params

  return useQuery({
    queryKey: ['offers', { limit, offset, status }],
    queryFn: () => getOffers({ limit, offset, status }),
    placeholderData: keepPreviousData, // Keep previous data while fetching new page
    staleTime: 30 * 1000, // Consider data fresh for 30 seconds
  })
}

/**
 * Hook to fetch paginated requests with React Query
 */
export function useRequests(
  params: PaginationParams & { status?: StatusFilter<RequestStatus> } = {},
) {
  const { limit = 20, offset = 0, status } = params

  return useQuery({
    queryKey: ['requests', { limit, offset, status }],
    queryFn: () => getRequests({ limit, offset, status }),
    placeholderData: keepPreviousData,
    staleTime: 30 * 1000,
  })
}

