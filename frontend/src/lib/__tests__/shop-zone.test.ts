import { afterEach, describe, expect, it, vi } from 'vitest'
import { shopZone } from '@/lib/shop-zone'

/**
 * The dashboard's chart buckets by calendar day, so the zone it names decides which day a post lands
 * on. Red if the fallback is dropped: a browser that refuses to answer would then send nothing, and
 * the server would bucket in UTC while the shop reads its own clock.
 */
describe('shopZone', () => {
  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('names the zone the browser is in', () => {
    vi.spyOn(Intl.DateTimeFormat.prototype, 'resolvedOptions').mockReturnValue({
      timeZone: 'Africa/Cairo',
    } as Intl.ResolvedDateTimeFormatOptions)

    expect(shopZone()).toBe('Africa/Cairo')
  })

  it('falls back to UTC rather than to nothing when the browser will not say', () => {
    vi.spyOn(Intl.DateTimeFormat.prototype, 'resolvedOptions').mockImplementation(() => {
      throw new Error('no zone here')
    })

    expect(shopZone()).toBe('UTC')
  })

  it('treats an empty zone as no zone', () => {
    vi.spyOn(Intl.DateTimeFormat.prototype, 'resolvedOptions').mockReturnValue({
      timeZone: '  ',
    } as Intl.ResolvedDateTimeFormatOptions)

    expect(shopZone()).toBe('UTC')
  })
})
