import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { addAlias, createMaster, getAliases, getMasters, renameMaster } from '@/api/curation'

/** The medications the shop has named. */
export function useMasters() {
  return useQuery({ queryKey: ['medications'], queryFn: () => getMasters(), staleTime: 30 * 1000 })
}

/** The spellings attached to one medication. */
export function useAliases(masterMedicationId: number | null) {
  return useQuery({
    queryKey: ['medications', masterMedicationId, 'aliases'],
    queryFn: () => getAliases(masterMedicationId as number),
    enabled: masterMedicationId !== null,
    staleTime: 30 * 1000,
  })
}

export function useCreateMaster() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (input: { name: string; form?: string }) => createMaster(input.name, input.form),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['medications'] }),
  })
}

export function useRenameMaster() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (input: { id: number; name: string; form?: string }) =>
      renameMaster(input.id, input.name, input.form),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['medications'] }),
  })
}

export function useAddAlias() {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: (input: { alias: string; masterMedicationId: number }) =>
      addAlias(input.alias, input.masterMedicationId),
    onSuccess: (_created, input) =>
      queryClient.invalidateQueries({ queryKey: ['medications', input.masterMedicationId, 'aliases'] }),
  })
}
