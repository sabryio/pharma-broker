import type { PriorityMedication } from '@contract/contract'

import { contract } from './contract'

export type { PriorityMedication }

/** One page of prioritised medications, and what the server could not read of it. */
export interface PriorityPage {
  priorities: PriorityMedication[]
  /** Priority rows the server could not read, by id. Empty is the normal answer. */
  unreadable: number[]
  /** Medications a shown priority names that the server could not read, by id. */
  medicationsUnreadable: number[]
  total: number
}

/** The medications this shop prioritises, newest first. */
export async function getPriorityMedications(): Promise<PriorityPage> {
  const result = await contract().priorityMedications.list()

  return {
    priorities: result.data,
    unreadable: result.unreadable,
    medicationsUnreadable: result.medications_unreadable,
    total: result.total,
  }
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
