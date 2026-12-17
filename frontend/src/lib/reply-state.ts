/**
 * Whether a message on the raw list can be replied to, and if not, which of the reasons it is.
 *
 * A disabled reply button with no reason is worse than a working one that fails: the person cannot
 * tell whether to wait, to re-link the session, or to give up. So each reason is a state with its own
 * sentence, and two reasons that would read identically to a shopkeeper are one state, not two.
 */
export type ReplyState =
  | { possible: true }
  | { possible: false; code: 'no_destination' | 'session_not_linked' | 'not_a_whatsapp_address'; sentence: string }

/**
 * What the row carries about where a reply would go. Both fields are optional because a message can
 * arrive before the sender is known - which is itself one of the states.
 */
export interface ReplyAddress {
  participantJid?: string | null
}

/**
 * `configured` is the server's own answer to "is a WhatsApp session linked": the screen cannot know,
 * and a button that is enabled because the browser guessed is the silent failure this replaces.
 */
export function replyState(row: ReplyAddress, configured: boolean): ReplyState {
  const jid = row.participantJid?.trim() ?? ''

  if (jid === '') {
    return {
      possible: false,
      code: 'no_destination',
      sentence:
        'No number to reply to: this message arrived without its sender, so there is nowhere to send an answer. Nothing to do here - it will not become replyable later.',
    }
  }

  if (!jid.includes('@')) {
    return {
      possible: false,
      code: 'not_a_whatsapp_address',
      sentence: `This message came from "${jid}", which is not a WhatsApp address, so it cannot be answered. Nothing to do here.`,
    }
  }

  if (!configured) {
    return {
      possible: false,
      code: 'session_not_linked',
      sentence:
        'Replies are not set up on this server yet: no WhatsApp session is linked, so nothing can be sent. Whoever installed this system has to link the session, and then this button works.',
    }
  }

  return { possible: true }
}
