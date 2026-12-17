import { describe, expect, it } from 'vitest'
import { describeAction, describeSubject } from '@/lib/audit'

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

describe('describeSubject', () => {
  it('names the subject and keeps its id', () => {
    expect(describeSubject('match', 2)).toBe('Match #2')
    expect(describeSubject('priority_medication', 7)).toBe('Priority medication #7')
  })

  it('falls back to the type for a subject it has no name for', () => {
    expect(describeSubject('offer', 9)).toBe('offer #9')
  })
})
