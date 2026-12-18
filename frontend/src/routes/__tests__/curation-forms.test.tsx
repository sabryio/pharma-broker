// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'

const renameMaster = vi.fn(async () => ({ id: 2, name: 'لوسك 500', form: 'كبسول', created_at: '', updated_at: '' }))
const addAlias = vi.fn(async () => ({ id: 9, alias: 'لوسك 500 مجم', master_medication_id: 2 }))
const createMaster = vi.fn(async () => ({ id: 3, name: 'جديد' }))

vi.mock('@/hooks/use-curation', () => ({
  useMasters: () => ({
    data: {
      masters: [{ id: 2, name: 'لوسك', form: 'كبسول', created_at: '', updated_at: '' }],
      unreadable: [],
    },
    isLoading: false,
    error: null,
  }),
  useAliases: () => ({ data: { aliases: [], unreadable: [] }, isLoading: false }),
  useCreateMaster: () => ({ mutateAsync: createMaster, isPending: false }),
  useRenameMaster: () => ({ mutateAsync: renameMaster, isPending: false }),
  useAddAlias: () => ({ mutateAsync: addAlias, isPending: false }),
}))

vi.mock('sonner', () => ({ toast: { success: vi.fn(), error: vi.fn() } }))

const { CurationPanel } = await import('@/routes/review-queue')

/**
 * A rename and a spelling actually reach the server with what was typed.
 *
 * Red if the forms nest inside each other again - the browser rewrites the markup, the submit goes
 * to the wrong form, and the request carries the old name while the screen looks like it worked.
 * That is exactly the bug this file exists to catch, and nothing else in the suite would notice:
 * the page renders, the button is there, and the row simply does not change.
 */
describe('the curation forms', () => {
  // Each case renders the panel once; without this the second case finds two rows.
  afterEach(cleanup)

  beforeEach(() => {
    renameMaster.mockClear()
    addAlias.mockClear()
    createMaster.mockClear()
  })

  it('renames a medication with the name typed into the pencil', async () => {
    render(<CurationPanel />)

    fireEvent.click(screen.getByLabelText('Rename لوسك'))

    const name = screen.getByDisplayValue('لوسك')
    fireEvent.change(name, { target: { value: 'لوسك 500' } })
    fireEvent.click(screen.getByText('Save'))

    await waitFor(() => expect(renameMaster).toHaveBeenCalledTimes(1))
    expect(renameMaster).toHaveBeenCalledWith({ id: 2, name: 'لوسك 500', form: 'كبسول' })
  })

  it('attaches the spelling typed into the row', async () => {
    render(<CurationPanel />)

    const spelling = screen.getByPlaceholderText('another spelling')
    fireEvent.change(spelling, { target: { value: 'لوسك 500 مجم' } })

    // The row's own submit button: the one beside the spelling field, not the card's Add medication.
    const plus = spelling.parentElement?.parentElement?.querySelector('button[type="submit"]')
    expect(plus).not.toBeNull()
    fireEvent.click(plus as HTMLButtonElement)

    await waitFor(() => expect(addAlias).toHaveBeenCalledTimes(1))
    expect(addAlias).toHaveBeenCalledWith({ alias: 'لوسك 500 مجم', masterMedicationId: 2 })
  })
})
