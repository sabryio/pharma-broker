import { useQuery } from '@tanstack/react-query'
import { contract } from '@/api/contract'
import { shopZone } from '@/lib/shop-zone'

/** The dashboard's counts, computed by the server from the tables the lists read. */
export function useStats() {
  return useQuery({
    queryKey: ['stats'],
    queryFn: async () => contract().stats.get({ tz: shopZone() }),
    staleTime: 30 * 1000,
  })
}
