import { describe, expect, it } from 'vitest'

import type { Offer as OfferRow, Request as RequestRow } from '@contract/contract'
import { pageOf, toOffer, toOfferStatus, toRequest, toRequestStatus } from '../offer-adapters'

const offerRow: OfferRow = {
  id: 7,
  message_id: 3,
  medication_name: 'اوجمنتين',
  quantity: '20 علبه',
  price: null,
  expiry: '4/27',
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
  quantity: '10 علب',
  target_price: '150.00',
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

describe('status translation', () => {
  // Red if a status the API answers stops mapping, or maps to the wrong badge word.
  it('maps every offer status', () => {
    expect(toOfferStatus('active')).toBe('Active')
    expect(toOfferStatus('matched')).toBe('Matched')
    expect(toOfferStatus('expired')).toBe('Expired')
    expect(toOfferStatus('withdrawn')).toBe('Cancelled')
  })

  // Red if a fulfilled request falls through to Matched again, which would lose the distinction
  // the requests page draws between matched and done.
  it('keeps a fulfilled request distinct', () => {
    expect(toRequestStatus('active')).toBe('Active')
    expect(toRequestStatus('matched')).toBe('Matched')
    expect(toRequestStatus('fulfilled')).toBe('Fulfilled')
    expect(toRequestStatus('withdrawn')).toBe('Cancelled')
  })

  it('carries the row through to the page shape', () => {
    const offer = toOffer(offerRow)
    const request = toRequest(requestRow)

    expect(offer.medication).toBe('اوجمنتين')
    expect(offer.expiry_info).toBe('4/27')
    expect(offer.ai_confidence).toBe(75)
    expect(offer.id).toBe('7')
    expect(request.status).toBe('Fulfilled')
    expect(request.ai_confidence).toBe(68)
  })
})
