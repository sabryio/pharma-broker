import { describe, expect, it } from 'vitest'
import { describeAction } from '@/lib/audit'

describe('describeAction', () => {
  it('names the actions the server writes', () => {
    expect(describeAction('match.confirmed')).toBe('Confirmed a match')
    expect(describeAction('match.rejected')).toBe('Rejected a match')
  })

  // Red if an unknown action starts being swallowed: a decision the screen cannot name is still a
  // decision someone made, and showing the code is how the next person learns it needs words.
  it('shows a code it has no words for instead of hiding the decision', () => {
    expect(describeAction('match.escalated')).toBe('match.escalated')
  })
})
