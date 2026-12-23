import { describe, expect, it } from 'vitest'

import { runSummary } from '@/routes/matches'

/**
 * What the run says about the pairs it never offered.
 *
 * The matcher refuses a pair whose two sides the shop's own dictionary calls two different
 * medications, and it refuses it before the model is asked. A refusal nobody reads is a pair silently
 * missing, which is the failure this sentence exists to prevent - so the count has to reach the screen,
 * and it has to say why rather than "nothing was found".
 */
describe('the matcher run summary', () => {
  // Red before the refusals were counted: a run that refused everything said "nothing was open to
  // compare", which reads as an empty shop rather than as a rule the shop itself set.
  it('says a refusal is a refusal, not an empty shop', () => {
    const sentence = runSummary(0, 0, 0, 3)

    expect(sentence).toContain('3 pairs were')
    expect(sentence).toContain('different medications')
    expect(sentence).not.toContain('Nothing was open to compare')
  })

  // Red if the count is dropped from the sentence that also reports pairings: the common case is some
  // paired and some refused, and a screen that reports only the first half hides the second.
  it('reports refusals alongside the pairings it made', () => {
    const sentence = runSummary(2, 5, 0, 1)

    expect(sentence).toContain('Paired 2 pairings out of 5 open posts')
    expect(sentence).toContain('1 pair was never offered')
  })

  it('says nothing about refusals when there were none', () => {
    const sentence = runSummary(2, 5, 0)

    expect(sentence).toBe('Paired 2 pairings out of 5 open posts.')
  })
})
