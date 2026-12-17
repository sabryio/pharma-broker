import { readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'

import { OFFER_FILTERS, OFFER_STATUSES, REQUEST_FILTERS, REQUEST_STATUSES, statusLabel } from '@/lib/status'

/**
 * The chips a page offers and the statuses its rows can show are one vocabulary.
 *
 * This file exists because they were not: the requests page offered All / Open / Fulfilled / Urgent
 * over rows that all said Active, so two of its four chips could only ever return nothing. That case
 * failed here first - "expected ['All','Active','Matched',…] to include 'Open'" - before the page was
 * changed.
 */

const CHIP = /<(?:button|Badge)[^>]*>\s*([A-Z][a-zA-Z]+)\s*<\/(?:button|Badge)>/g

function chipsOf(page: string): string[] {
  const source = readFileSync(new URL(`../../routes/${page}`, import.meta.url), 'utf8')

  return [...source.matchAll(CHIP)].map((match) => match[1] ?? '').filter((label) => label.length > 0 && label.length < 20)
}

describe('the status vocabulary', () => {
  it('offers a chip for every status the server can answer, and nothing else', () => {
    expect(OFFER_FILTERS.map((choice) => choice.value)).toEqual(OFFER_STATUSES)
    expect(REQUEST_FILTERS.map((choice) => choice.value)).toEqual(REQUEST_STATUSES)
  })

  it('keeps "all" out of the chip row, because it is not a status', () => {
    // Red if "All" returns as a peer of the statuses: beside Active and Matched it reads as one of
    // them, and at chip size the word renders as "AI" - which this app uses to mean something else.
    expect(OFFER_FILTERS.some((choice) => choice.value === ('all' as never))).toBe(false)
    expect(REQUEST_FILTERS.some((choice) => choice.value === ('all' as never))).toBe(false)
  })

  it('names a status in words, never the server code', () => {
    expect(statusLabel('active')).toBe('Active')
    expect(statusLabel('fulfilled')).toBe('Fulfilled')
    expect(statusLabel('pending')).toBe('Pending')
  })

  it('leaves no hand-written chip in either page', () => {
    // Red if a chip is typed into the JSX again instead of coming from the vocabulary: the chips
    // are rendered from OFFER_FILTERS and REQUEST_FILTERS, so a literal here is drift starting.
    expect(chipsOf('requests.tsx')).toEqual([])
    expect(chipsOf('offers.tsx')).toEqual([])
  })
})
