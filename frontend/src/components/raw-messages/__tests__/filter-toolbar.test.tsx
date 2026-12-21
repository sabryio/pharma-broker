// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { FilterToolbar } from '@/components/raw-messages/filter-toolbar'
import { defaultFilters } from '@/components/raw-messages/types'

/**
 * The filter toolbar says what the page asks the server for.
 *
 * Red if a control stops reporting: the page keeps the old filters, the request goes out unchanged,
 * and the screen looks like the filter did nothing rather than like the control is broken.
 */
function renderToolbar(filters = defaultFilters, onFiltersChange = vi.fn()) {
  render(
    <FilterToolbar
      filters={filters}
      onFiltersChange={onFiltersChange}
      onRefresh={() => {}}
      isRefreshing={false}
      totalCount={11}
    />,
  )

  return onFiltersChange
}

describe('the filter toolbar', () => {
  afterEach(cleanup)

  it('sends what was typed, with the filters that were already set', () => {
    const onFiltersChange = renderToolbar({ ...defaultFilters, status: 'error' })

    fireEvent.change(screen.getByPlaceholderText('Search messages...'), {
      target: { value: 'لوسك' },
    })

    expect(onFiltersChange).toHaveBeenCalledWith(
      expect.objectContaining({ search: 'لوسك', status: 'error' }),
    )
  })

  // The bug this replaced: clearing the two dates set each one from the props the render closed over,
  // so the second write undid the first and the start date survived "Clear dates".
  it('clears both dates at once', () => {
    const onFiltersChange = renderToolbar({
      ...defaultFilters,
      startDate: '2026-12-01',
      endDate: '2026-12-20',
    })

    fireEvent.click(screen.getByLabelText('Clear dates'))

    expect(onFiltersChange).toHaveBeenCalledWith(
      expect.objectContaining({ startDate: '', endDate: '' }),
    )
  })

  // A range the contract refuses never reaches the page: an empty page would read as "no messages".
  it('refuses a start date after the end date, and says so', () => {
    const onFiltersChange = renderToolbar({
      ...defaultFilters,
      startDate: '2026-12-20',
      endDate: '2026-12-10',
    })

    expect(screen.getByText('The start date is after the end date')).toBeDefined()
    expect(onFiltersChange).not.toHaveBeenCalled()
  })
})
