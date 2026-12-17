import { describe, expect, it } from 'vitest'
import { z } from 'zod'
import { firstIssue } from '@/lib/form'

describe('firstIssue', () => {
  const schema = z.object({
    master_medication_id: z.number().int().positive('Choose a medication'),
  })

  it('says nothing when the value is valid', () => {
    expect(firstIssue(schema, { master_medication_id: 3 })).toBeUndefined()
  })

  // Red if the form ever grows a message of its own: the words come from the contract's schema.
  it("shows the schema own words for an invalid value", () => {
    expect(firstIssue(schema, { master_medication_id: 0 })).toBe('Choose a medication')
  })

  it('answers a message even for a shape the schema did not expect', () => {
    expect(firstIssue(schema, null)).toBeTypeOf('string')
  })
})
