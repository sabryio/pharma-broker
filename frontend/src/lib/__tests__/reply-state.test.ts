import { describe, expect, it } from 'vitest'

import { replyState } from '../reply-state'

/// A gateway that is set up and whose session can send.
const live = { configured: true, status: 'connected' }
/// No gateway configured at all: the sentence names the install, because a person has to link it.
const unconfigured = { configured: false, status: 'unconfigured' }

describe('whether a message can be replied to', () => {
  it('allows a reply when there is an address and a session', () => {
    expect(replyState({ participantJid: '201000000000@s.whatsapp.net' }, live)).toEqual({ possible: true })
  })

  // The case that used to be a toast reading "Participant JID is missing": the sentence has to say
  // what is wrong and whether anything can be done, so a change back to a silent disabled button
  // goes red here.
  it('names a message that arrived without its sender', () => {
    const state = replyState({ participantJid: null }, live)

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.code).toBe('no_destination')
    expect(state.sentence).toContain('No number to reply to')
    expect(state.sentence).toContain('will not become replyable later')
  })

  it('names an unlinked session and says who can fix it', () => {
    const state = replyState({ participantJid: '201000000000@s.whatsapp.net' }, unconfigured)

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.code).toBe('session_not_linked')
    expect(state.sentence).toContain('no WhatsApp session is linked')
    expect(state.sentence).toContain('then this button works')
  })

  it('names an address that is not a WhatsApp one', () => {
    const state = replyState({ participantJid: '201000000000' }, live)

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.code).toBe('not_a_whatsapp_address')
    expect(state.sentence).toContain('not a WhatsApp address')
  })

  // The two sentences that used to be one. A dropped session is not an unconfigured server: the link
  // exists, so re-linking it is not the fix, and the sentence has to say what actually has to happen.
  // Red if the gate goes back to reading only `configured` - the disconnected case would then return
  // `possible: true` and the button would promise a send that cannot happen.
  it('tells a dropped session apart from an unconfigured server', () => {
    const dropped = replyState(
      { participantJid: '201000000000@s.whatsapp.net' },
      { configured: true, status: 'disconnected' },
    )
    const never = replyState({ participantJid: '201000000000@s.whatsapp.net' }, unconfigured)

    expect(dropped.possible).toBe(false)
    expect(never.possible).toBe(false)
    if (dropped.possible || never.possible) return

    expect(dropped.code).toBe('session_not_live')
    expect(never.code).toBe('session_not_linked')
    expect(dropped.sentence).toContain('disconnected')
    expect(dropped.sentence).not.toContain('no WhatsApp session is linked')
    expect(never.sentence).toContain('no WhatsApp session is linked')
    expect(dropped.sentence).not.toBe(never.sentence)
  })

  it('says the gateway did not answer rather than inventing a state for it', () => {
    const state = replyState(
      { participantJid: '201000000000@s.whatsapp.net' },
      { configured: true, status: 'unreachable' },
    )

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.code).toBe('session_not_live')
    expect(state.sentence).toContain('did not answer')
    expect(state.sentence).toContain('has to be running')
  })

  it('names the state the gateway reported, not a generic one', () => {
    const state = replyState(
      { participantJid: '201000000000@s.whatsapp.net' },
      { configured: true, status: 'qr_pending' },
    )

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.sentence).toContain('qr_pending')
  })
})

/**
 * The refusal says why, when the gateway said why.
 *
 * The reason is stored now (`session_states`), so a sentence that says only "the session is
 * disconnected" throws away the one fact that tells a shopkeeper whether to wait, to sign the phone
 * back in, or to call whoever installed the system. Red if the reason stops reaching the sentence, and
 * red if a code the app has never seen is dropped instead of quoted.
 */
describe('a session that dropped for a reason', () => {
  const address = { participantJid: '201000000000@s.whatsapp.net' }

  it('names the reason in words a shopkeeper reads', () => {
    const state = replyState(address, { configured: true, status: 'disconnected', reason: 'logged_out' })

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.code).toBe('session_not_live')
    expect(state.sentence).toContain('the phone signed out of WhatsApp')
    // The code itself is not the sentence; it is the fallback for codes we do not know.
    expect(state.sentence).not.toContain('logged_out')
  })

  it('quotes a reason it has no words for rather than dropping it', () => {
    const state = replyState(address, { configured: true, status: 'disconnected', reason: 're_pairing' })

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.sentence).toContain('the gateway said "re_pairing"')
  })

  it('says nothing extra when the gateway gave no reason', () => {
    const state = replyState(address, { configured: true, status: 'disconnected', reason: null })

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.sentence).toContain('the session has to connect again')
    expect(state.sentence).not.toContain('The gateway said why')
  })
})
