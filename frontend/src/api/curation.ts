import { contract } from './contract'

/** A medication as the shop names it. Aliases are the spellings a post might use for it. */
export interface MasterMedication {
  id: number
  name: string
  form: string | null
  createdAt: string
}

export interface MedicationAlias {
  id: number
  alias: string
  masterMedicationId: number
}

export async function getMasters(page = 1, perPage = 100): Promise<MasterMedication[]> {
  const result = await contract().medications.list({ page, per_page: perPage })

  return result.data.map((row) => ({
    id: row.id,
    name: row.name,
    form: row.form ?? null,
    createdAt: row.created_at,
  }))
}

export async function createMaster(name: string, form?: string): Promise<MasterMedication> {
  const result = await contract().medications.create({ name, form })

  return { id: result.id, name: result.name, form: form ?? null, createdAt: '' }
}

/**
 * Correct a medication's name. The spellings stay attached, because they point at the medication
 * itself - a typo on the first day is fixable without retyping what the shop taught the system.
 */
export async function renameMaster(
  id: number,
  name: string,
  form?: string,
): Promise<MasterMedication> {
  const result = await contract().medications.rename({ master_medication: id, name, form })

  return { id: result.id, name: result.name, form: result.form ?? null, createdAt: '' }
}

/** The spellings attached to one medication, which is what a curator adds to and reads. */
export async function getAliases(masterMedicationId: number): Promise<MedicationAlias[]> {
  const result = await contract().medications.aliases({
    master_medication: masterMedicationId,
    page: 1,
    per_page: 100,
  })

  return result.data.map((row) => ({
    id: row.id,
    alias: row.alias,
    masterMedicationId: row.master_medication_id,
  }))
}

export async function addAlias(alias: string, masterMedicationId: number): Promise<MedicationAlias> {
  const result = await contract().medications.addAlias({ alias, master_medication_id: masterMedicationId })

  return { id: result.id, alias: result.alias, masterMedicationId }
}
