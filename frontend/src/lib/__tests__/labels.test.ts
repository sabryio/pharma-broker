import { describe, expect, it } from 'vitest'
import { groupKindLabel, readingSourceLabel, statusLabel } from '@/lib/status'

describe('the words a screen shows for a server code', () => {
  it('names a chat kind', () => {
    expect(groupKindLabel('group')).toBe('Group chat')
    expect(groupKindLabel('direct')).toBe('Direct message')
  })

  it('names how a message was read, and says nothing when it was not', () => {
    expect(readingSourceLabel('model')).toBe('Model')
    expect(readingSourceLabel('fallback')).toBe('Fallback')
    expect(readingSourceLabel(null)).toBe('—')
  })

  // A code this file has not been taught still reads as a word rather than as `pending`.
  it('capitalises a code it has no words for', () => {
    expect(statusLabel('pending')).toBe('Pending')
    expect(statusLabel('confirmed')).toBe('Confirmed')
    expect(groupKindLabel('broadcast')).toBe('Broadcast')
  })
})
