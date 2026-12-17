import { describe, expect, it } from 'vitest'

import { replyState } from '../reply-state'

describe('whether a message can be replied to', () => {
  it('allows a reply when there is an address and a session', () => {
    expect(replyState({ participantJid: '201000000000@s.whatsapp.net' }, true)).toEqual({ possible: true })
  })

  // The case that used to be a toast reading "Participant JID is missing": the sentence has to say
  // what is wrong and whether anything can be done, so a change back to a silent disabled button
  // goes red here.
  it('names a message that arrived without its sender', () => {
    const state = replyState({ participantJid: null }, true)

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.code).toBe('no_destination')
    expect(state.sentence).toContain('No number to reply to')
    expect(state.sentence).toContain('will not become replyable later')
  })

  it('names an unlinked session and says who can fix it', () => {
    const state = replyState({ participantJid: '201000000000@s.whatsapp.net' }, false)

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.code).toBe('session_not_linked')
    expect(state.sentence).toContain('no WhatsApp session is linked')
    expect(state.sentence).toContain('then this button works')
  })

  it('names an address that is not a WhatsApp one', () => {
    const state = replyState({ participantJid: '201000000000' }, true)

    expect(state.possible).toBe(false)
    if (state.possible) return

    expect(state.code).toBe('not_a_whatsapp_address')
    expect(state.sentence).toContain('not a WhatsApp address')
  })
})
