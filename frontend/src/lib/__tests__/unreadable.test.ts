import { describe, expect, it } from 'vitest'

import { pairingSentence, prioritySentence, rowsSentence } from '@/lib/unreadable'

/**
 * The banner says which row, not only how many.
 *
 * Red if a sentence drops the ids, drops the kind ("1 row" where it could be a pairing, an offer or
 * a request), or stops saying a shown row is missing a side: each of those leaves a reader unable to
 * find the row the server is talking about.
 */
describe('what a list says about the rows it could not read', () => {
  it('says nothing when nothing is wrong', () => {
    expect(pairingSentence([], { offers: [], requests: [] })).toBeNull()
    expect(prioritySentence([], [])).toBeNull()
  })

  it('names the pairing that could not be read', () => {
    const sentence = pairingSentence([7], { offers: [], requests: [] })

    expect(sentence).toContain('1 pairing could not be read')
    expect(sentence).toContain('Its id is 7.')
    expect(sentence).toContain('still in the shop')
  })

  it('names the side a shown pairing is missing, apart from a pairing that is missing', () => {
    const sentence = pairingSentence([], { offers: [4], requests: [] })

    expect(sentence).toContain('1 offer could not be read')
    expect(sentence).toContain('shown with the offer absent')
    expect(sentence).toContain('Its id is 4.')
    // The pairing is shown, so it must not be counted as a pairing the reader cannot see.
    expect(sentence).not.toContain('pairing could not be read')
  })

  it('keeps both kinds apart when both happened', () => {
    const sentence = pairingSentence([7, 8], { offers: [4], requests: [5, 6] })

    expect(sentence).toContain('2 pairings could not be read')
    expect(sentence).toContain('Their ids are 7, 8.')
    expect(sentence).toContain('1 offer could not be read')
    expect(sentence).toContain('2 requests could not be read')
    expect(sentence).toContain('Their ids are 5, 6.')
  })

  it('names the messages a single-kind list could not read', () => {
    expect(rowsSentence([], 'message', 'messages')).toBeNull()

    const sentence = rowsSentence([7, 8], 'message', 'messages')

    expect(sentence).toContain('2 messages could not be read')
    expect(sentence).toContain('Their ids are 7, 8.')
    expect(sentence).toContain('still in the shop')
  })

  it('says a priority row is missing, and separately that a medication name is', () => {
    const unread = prioritySentence([3], [])
    const unnamed = prioritySentence([], [9])

    expect(unread).toContain('1 row could not be read')
    expect(unread).toContain('Its id is 3.')
    expect(unnamed).toContain('1 medication could not be read')
    expect(unnamed).toContain("the medication's id instead of its name")
    expect(unnamed).toContain('Its id is 9.')
  })
})
