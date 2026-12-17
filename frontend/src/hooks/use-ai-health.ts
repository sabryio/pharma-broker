import { useQuery } from '@tanstack/react-query'
import { getAiHealth } from '@/api/ai-health'

/**
 * The reader's state. Refreshes every 15 seconds: the reading queue is not fast-moving, and the
 * question this screen answers changes only when a message is read.
 */
export function useAiHealth() {
  return useQuery({
    queryKey: ['ai-health'],
    queryFn: getAiHealth,
    refetchInterval: 15000,
    staleTime: 5000,
  })
}
