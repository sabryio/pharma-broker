import { useQuery } from '@tanstack/react-query'
import { contract } from '@/api/contract'

/**
 * Who the session belongs to, as the server holds them. The header prints this rather than a
 * constant: a name on a screen is the one figure nobody checks, so it has to be the real one.
 */
export function useSession() {
  return useQuery({
    queryKey: ['session'],
    queryFn: async () => contract().session.show({}),
    staleTime: 5 * 60 * 1000,
  })
}
