import type { MasterMedication, MedicationAlias } from '@contract/contract'

import { contract } from './contract'

export type { MasterMedication, MedicationAlias }

/** One page of the medications the shop named, and what the server could not read of it. */
export interface MastersPage {
  masters: MasterMedication[]
  /** Medication ids the server could not read. Empty is the normal answer. */
  unreadable: number[]
}

export async function getMasters(page = 1, perPage = 100): Promise<MastersPage> {
  const result = await contract().medications.list({ page, per_page: perPage })

  return { masters: result.data, unreadable: result.unreadable }
}

export async function createMaster(name: string, form?: string): Promise<MasterMedication> {
  const result = await contract().medications.create({ name, form })

  return { ...result, form: form ?? null, created_at: '', updated_at: '' }
}

/** The spellings attached to one medication, which is what a curator adds to and reads. */
/** The spellings of one medication, and the ids the server could not read. */
export interface AliasesPage {
  aliases: MedicationAlias[]
  unreadable: number[]
}

export async function getAliases(masterMedicationId: number): Promise<AliasesPage> {
  const result = await contract().medications.aliases({
    master_medication: masterMedicationId,
    page: 1,
    per_page: 100,
  })

  return { aliases: result.data, unreadable: result.unreadable }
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
