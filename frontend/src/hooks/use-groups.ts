import { useQuery } from '@tanstack/react-query'
import { getGroups } from '@/api/groups'

/** The conversations this shop reads. */
export function useGroups() {
  return useQuery({
    queryKey: ['groups'],
    queryFn: () => getGroups(),
    staleTime: 30 * 1000,
  })
}
