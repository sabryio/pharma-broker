import { keepPreviousData, useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { getMatches, reviewMatch, runMatcher, type MatchStatus } from '@/api/matches'

/** A page of pairings, narrowed by status when the page asks for one. */
export function useMatches(
  params: { page?: number; perPage?: number; status?: MatchStatus | 'all' } = {},
) {
  return useQuery({
    queryKey: ['matches', params],
    queryFn: () => getMatches(params),
    placeholderData: keepPreviousData,
    staleTime: 15 * 1000,
  })
}

/** Run the matcher and refresh every list that could have changed. */
export function useRunMatcher() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: runMatcher,
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['matches'] }),
  })
}

/** Confirm or reject a pairing. */
export function useReviewMatch() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (input: { id: number; status: MatchStatus; notes?: string; agreedPrice?: string }) =>
      reviewMatch(input.id, input.status, input.notes, input.agreedPrice),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['matches'] }),
  })
}
