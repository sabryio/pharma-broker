import { describe, expect, it } from 'vitest'

import { parseDay } from '@/components/ui/date-field'

describe('parseDay', () => {
  it('reads a day written dd/mm/yyyy', () => {
    expect(parseDay('03/12/2026')).toEqual({ ok: true, value: '2026-12-03' })
  })

  it('accepts a single-digit day and month', () => {
    expect(parseDay('3/12/2026')).toEqual({ ok: true, value: '2026-12-03' })
    expect(parseDay('3/2/2026')).toEqual({ ok: true, value: '2026-02-03' })
  })

  it('accepts the three separators a shop types', () => {
    expect(parseDay('03-12-2026')).toEqual({ ok: true, value: '2026-12-03' })
    expect(parseDay('03.12.2026')).toEqual({ ok: true, value: '2026-12-03' })
  })

  it('refuses a day the calendar does not have', () => {
    expect(parseDay('31/02/2026')).toEqual({ ok: false, reason: 'impossible' })
    expect(parseDay('32/01/2026')).toEqual({ ok: false, reason: 'impossible' })
    expect(parseDay('01/13/2026')).toEqual({ ok: false, reason: 'impossible' })
  })

  it('refuses a two-digit year rather than guessing the century', () => {
    expect(parseDay('3/12/26')).toEqual({ ok: false, reason: 'shape' })
  })

  it('refuses anything it cannot read, without guessing the order', () => {
    expect(parseDay('tomorrow')).toEqual({ ok: false, reason: 'shape' })
    expect(parseDay('3 December 2026')).toEqual({ ok: false, reason: 'shape' })
    expect(parseDay('')).toEqual({ ok: false, reason: 'shape' })
    expect(parseDay('03/12')).toEqual({ ok: false, reason: 'shape' })
  })

  it('reads 03/12 as the third of December, never as March', () => {
    expect(parseDay('03/12/2026')).toEqual({ ok: true, value: '2026-12-03' })
    expect(parseDay('12/03/2026')).toEqual({ ok: true, value: '2026-03-12' })
  })
})
