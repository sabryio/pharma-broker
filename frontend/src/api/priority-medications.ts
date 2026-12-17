import type { PriorityMedication } from '@contract/contract'

import { contract } from './contract'

export type { PriorityMedication }

/** The medications this shop prioritises, newest first. */
export async function getPriorityMedications(): Promise<PriorityMedication[]> {
  const result = await contract().priorityMedications.list()

  return result.data
}

/** Mark a medication as a priority. `activeFrom` absent means it always was one. */
export async function addPriorityMedication(
  masterMedicationId: number,
  activeFrom?: string,
): Promise<void> {
  await contract().priorityMedications.create({
    master_medication_id: masterMedicationId,
    active_from: activeFrom,
  })
}

/** Stop prioritising a medication. The medication itself stays. */
export async function removePriorityMedication(id: number): Promise<void> {
  await contract().priorityMedications.remove({ priority_medication: id })
}
