import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'

import { getGroups, syncGroups } from '@/api/groups'

/** The conversations this shop reads. */
export function useGroups() {
  return useQuery({
    queryKey: ['groups'],
    queryFn: () => getGroups(),
    staleTime: 30 * 1000,
  })
}

/**
 * Ask the gateway for its groups and write the names that changed.
 *
 * The chats list is invalidated on success because a rename is exactly what the table shows - but only
 * when something was written: a sync that changed nothing must not make the page refetch to prove it.
 */
export function useSyncGroups() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: () => syncGroups(),
    onSuccess: (result) => {
      if ((result.written ?? 0) > 0) {
        void queryClient.invalidateQueries({ queryKey: ['groups'] })
      }
    },
  })
}
