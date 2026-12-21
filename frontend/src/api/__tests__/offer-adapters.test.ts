import { describe, expect, it } from 'vitest'

import type { Offer as OfferRow, Request as RequestRow } from '@contract/contract'
import { pageOf, toOffer, toRequest } from '../offer-adapters'
import { statusLabel } from '@/lib/status'

const offerRow: OfferRow = {
  id: 7,
  message_id: 3,
  medication_name: 'اوجمنتين',
  concentration: '1جم',
  status: 'active',
  reading_id: 1,
  confidence: 75,
  created_at: '2026-12-17T13:36:45.752045Z',
  updated_at: '2026-12-17T13:36:45.752045Z',
}

const requestRow: RequestRow = {
  id: 4,
  message_id: 2,
  medication_name: 'لوسك',
  status: 'fulfilled',
  reading_id: null,
  confidence: 68,
  created_at: '2026-12-17T13:36:45.752045Z',
  updated_at: '2026-12-17T13:36:45.752045Z',
}

describe('pageOf', () => {
  // Red if the offset arithmetic slips: page 2 of 10 starts at offset 10, and the pages ask for
  // offsets in multiples of their page size.
  it('turns an offset into a page number', () => {
    expect(pageOf({ limit: 10, offset: 0 })).toEqual({ page: 1, per_page: 10 })
    expect(pageOf({ limit: 10, offset: 10 })).toEqual({ page: 2, per_page: 10 })
    expect(pageOf({ limit: 10, offset: 30 })).toEqual({ page: 4, per_page: 10 })
  })

  // Red if the default page size or the zero guard goes: the API rejects per_page 0.
  it('never asks for a page size below one', () => {
    expect(pageOf({})).toEqual({ page: 1, per_page: 20 })
    expect(pageOf({ limit: 0, offset: 5 })).toEqual({ page: 6, per_page: 1 })
  })
})

describe('status words', () => {
  // The adapter carries the server's own status code now; the word a person reads comes from one
  // place, so a badge cannot say "Cancelled" for a status the chips call "Withdrawn" - which is
  // exactly what the two vocabularies used to do.
  it('keeps the server code on the row and names it in words', () => {
    const offer = toOffer(offerRow)
    const request = toRequest(requestRow)

    expect(offer.status).toBe('active')
    expect(request.status).toBe('fulfilled')
    expect(statusLabel('active')).toBe('Active')
    expect(statusLabel('withdrawn')).toBe('Withdrawn')
    expect(statusLabel('fulfilled')).toBe('Fulfilled')
  })

  it('carries the row through to the page shape', () => {
    const offer = toOffer(offerRow)
    const request = toRequest(requestRow)

    expect(offer.medication).toBe('اوجمنتين')
    // The post no longer carries an expiry, so the adapter reports none rather than a value.
    expect(offer.expiry_info).toBeNull()
    // The strength the reading did state is carried, not dropped into a null meaning "not stated".
    expect(offer.concentration).toBe('1جم')
    expect(request.concentration).toBeNull()
    expect(offer.ai_confidence).toBe(75)
    expect(offer.id).toBe('7')
    expect(request.ai_confidence).toBe(68)
  })

  // Red before the adapter stopped inventing values: every row said `Normal`, a nil UUID for both ids,
  // `0` matches and `false` curated, none of which anything had computed. Nothing renders them today,
  // which is exactly why a default survives, so the assertion is on the row rather than on a screen.
  it('does not invent the columns the server does not send', () => {
    const offer = toOffer(offerRow)
    const request = toRequest(requestRow)

    for (const row of [offer, request]) {
      expect(row.urgency_level).toBeNull()
      expect(row.participant_id).toBeNull()
      expect(row.group_id).toBeNull()
      expect(row.confirmed_match_count).toBeNull()
      expect(row.medication_curated).toBeNull()
    }
  })
})
