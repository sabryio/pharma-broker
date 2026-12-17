import type { MasterMedication, MedicationAlias } from '@contract/contract'

import { contract } from './contract'

export type { MasterMedication, MedicationAlias }

export async function getMasters(page = 1, perPage = 100): Promise<MasterMedication[]> {
  const result = await contract().medications.list({ page, per_page: perPage })

  return result.data
}

export async function createMaster(name: string, form?: string): Promise<MasterMedication> {
  const result = await contract().medications.create({ name, form })

  return { ...result, form: form ?? null, created_at: '', updated_at: '' }
}

/** The spellings attached to one medication, which is what a curator adds to and reads. */
export async function getAliases(masterMedicationId: number): Promise<MedicationAlias[]> {
  const result = await contract().medications.aliases({
    master_medication: masterMedicationId,
    page: 1,
    per_page: 100,
  })

  return result.data
}

export async function addAlias(alias: string, masterMedicationId: number): Promise<MedicationAlias> {
  const result = await contract().medications.addAlias({ alias, master_medication_id: masterMedicationId })

  return { ...result, master_medication_id: masterMedicationId, created_at: '', updated_at: '' }
}

/**
 * Correct a medication's name. The spellings stay attached, because they point at the medication
 * itself - a typo on the first day is fixable without retyping what the shop taught the system.
 */
export async function renameMaster(id: number, name: string, form?: string): Promise<MasterMedication> {
  const result = await contract().medications.rename({ master_medication: id, name, form })

  return { ...result, form: result.form ?? null, created_at: '', updated_at: '' }
}
