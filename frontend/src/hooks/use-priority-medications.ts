import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import {
  addPriorityMedication,
  getPriorityMedications,
  removePriorityMedication,
} from '@/api/priority-medications'

/** The medications this shop prioritises. */
export function usePriorityMedications() {
  return useQuery({
    queryKey: ['priority-medications'],
    queryFn: getPriorityMedications,
    staleTime: 30 * 1000,
  })
}

export function useAddPriorityMedication() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (input: { masterMedicationId: number; activeFrom?: string }) =>
      addPriorityMedication(input.masterMedicationId, input.activeFrom),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['priority-medications'] }),
  })
}

export function useRemovePriorityMedication() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (id: number) => removePriorityMedication(id),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['priority-medications'] }),
  })
}
