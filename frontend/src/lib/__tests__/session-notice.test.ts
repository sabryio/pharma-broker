import { describe, expect, it } from 'vitest'
import { ageWords, sessionNotice } from '@/lib/session-notice'

/**
 * The strip says three different things, because they need three different people.
 *
 * Red if the situations collapse into one sentence: a shopkeeper who reads "WhatsApp is not working"
 * for a signed-out phone, a dead gateway and an unconfigured server learns to stop reading the strip,
 * and then misses the one that mattered.
 */
const now = Date.parse('2026-12-21T12:00:00Z')

describe('what the strip says about the session', () => {
  it('says nothing at all when the session is fine', () => {
    expect(
      sessionNotice({ configured: true, status: 'connected', since: '2026-12-21T11:55:00Z', source: 'event' }, now),
    ).toBeNull()
  })

  // The case that would ship a bug: no answer yet is not a dropped session.
  it('says nothing before the server has answered', () => {
    expect(sessionNotice(undefined, now)).toBeNull()
  })

  it('names a signed-out phone as a person-shaped problem, with the reason in words', () => {
    const notice = sessionNotice(
      { configured: true, status: 'disconnected', reason: 'logged_out', since: '2026-12-21T11:55:00Z', source: 'event' },
      now,
    )

    expect(notice).toContain('the phone signed out of WhatsApp')
    expect(notice).toContain('Nothing can be sent until it connects again')
    // The code itself never reaches the sentence.
    expect(notice).not.toContain('logged_out')
  })

  it('names an unreachable gateway as the gateway or the network, not a setting', () => {
    const notice = sessionNotice({ configured: true, status: 'unreachable', since: null, source: 'none' }, now)

    expect(notice).toContain('gateway is not answering')
    expect(notice).toContain('not a setting in this app')
    // A different problem from a signed-out phone, so it must not borrow that sentence.
    expect(notice).not.toContain('session was last heard')
  })

  it('names a server with nothing linked as something the installer has to do', () => {
    const notice = sessionNotice({ configured: false, status: 'unconfigured' }, now)

    expect(notice).toContain('no WhatsApp session is linked')
    expect(notice).toContain('Whoever installed it')
  })

  // A fact about six hours ago is not a fact about now, and the sentence has to say which it is.
  it('says when the gateway was last heard rather than implying it is certain about now', () => {
    const notice = sessionNotice(
      { configured: true, status: 'disconnected', reason: 'connection_lost', since: '2026-12-21T06:00:00Z', source: 'event' },
      now,
    )

    expect(notice).toContain('was last heard')
    expect(notice).toContain('6 hours ago')
  })

  it('says what a probe found as the present, because it was asked just now', () => {
    const notice = sessionNotice(
      { configured: true, status: 'connecting', since: '2026-12-21T11:59:30Z', source: 'probe' },
      now,
    )

    expect(notice).toContain('session is connecting')
    expect(notice).not.toContain('was last heard')
  })

  it('quotes a reason it has no words for rather than dropping it', () => {
    const notice = sessionNotice(
      { configured: true, status: 'disconnected', reason: 're_pairing', since: '2026-12-21T11:59:00Z', source: 'event' },
      now,
    )

    expect(notice).toContain('the gateway said "re_pairing"')
  })
})

describe('how old a fact is', () => {
  it('counts in the units a person would use', () => {
    expect(ageWords('2026-12-21T11:59:40Z', now)).toBe('just now')
    expect(ageWords('2026-12-21T11:59:00Z', now)).toBe('a minute ago')
    expect(ageWords('2026-12-21T11:30:00Z', now)).toBe('30 minutes ago')
    expect(ageWords('2026-12-21T11:00:00Z', now)).toBe('an hour ago')
    expect(ageWords('2026-12-21T06:00:00Z', now)).toBe('6 hours ago')
  })

  it('says nothing when there is no time to count from', () => {
    expect(ageWords(null, now)).toBe('')
    expect(ageWords('not a date', now)).toBe('')
  })
})
