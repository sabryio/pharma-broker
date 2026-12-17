import { useQuery } from '@tanstack/react-query'
import { getAuditEvents } from '@/api/audit-events'

/** The audit feed: every decision this app recorded, newest first. */
export function useAuditEvents() {
  return useQuery({
    queryKey: ['audit-events'],
    queryFn: getAuditEvents,
    staleTime: 15 * 1000,
  })
}
