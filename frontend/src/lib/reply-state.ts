/**
 * Whether a message on the raw list can be replied to, and if not, which of the reasons it is.
 *
 * A disabled reply button with no reason is worse than a working one that fails: the person cannot
 * tell whether to wait, to re-link the session, or to give up. So each reason is a state with its own
 * sentence, and two reasons that would read identically to a shopkeeper are one state, not two.
 */
export type ReplyState =
  | { possible: true }
  | {
      possible: false
      code: 'no_destination' | 'session_not_linked' | 'session_not_live' | 'not_a_whatsapp_address'
      sentence: string
    }

/**
 * What the row carries about where a reply would go. Both fields are optional because a message can
 * arrive before the sender is known - which is itself one of the states.
 */
export interface ReplyAddress {
  participantJid?: string | null
}

/**
 * Two facts from the server, and they are different claims: `configured` is "a gateway is set up",
 * `status` is "that gateway's session can send right now" (`connected`, or the gateway's own word for
 * why not, or `unreachable` when it did not answer). The screen cannot know either, and a button
 * enabled because the browser guessed is the silent failure this replaces.
 */
export function replyState(
  row: ReplyAddress,
  session: { configured: boolean; status: string; reason?: string | null },
): ReplyState {
  const configured = session.configured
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

  // Configured and still not sending: the gateway answered, and its session is not connected. This
  // is a different sentence from the one above because it needs a different thing from the reader -
  // the link exists, so re-linking it is not the fix; the session has to come back.
  if (session.status !== 'connected') {
    const why = reasonWords(session.reason)

    return {
      possible: false,
      code: 'session_not_live',
      sentence:
        session.status === 'unreachable'
          ? 'The WhatsApp gateway did not answer, so nothing can be sent right now. This is not a setting to change: the gateway has to be running, and this button works once it answers.'
          : `The WhatsApp session is ${session.status}, so nothing can be sent right now. This is not a setting to change: the session has to connect again, and this button works once it does.${why}`,
    }
  }

  return { possible: true }
}

/**
 * Why the gateway said the session dropped, in the reader's words.
 *
 * The gateway answers with a code (`logged_out`, `temp_banned`), and a code on screen is the thing
 * this file exists to prevent. The list is the one `actions/session_events.rs` classifies server-side,
 * so a reason this build has never seen is shown as the gateway's own word in quotes rather than
 * dropped or guessed at - a shopkeeper quoting `re_pairing` to whoever installed the system is more
 * use than a sentence that says "something went wrong".
 */
const REASONS: Record<string, string> = {
  logged_out: 'the phone signed out of WhatsApp',
  account_locked: 'the account is locked',
  temp_banned: 'the account is temporarily banned',
  credentials_expired: "the session's credentials expired",
  client_outdated: 'the WhatsApp client is out of date',
  connect_failed: 'the connection failed',
  connection_lost: 'the connection dropped',
}

export function reasonWords(reason: string | null | undefined): string {
  const code = reason?.trim()

  if (!code) {
    return ''
  }

  const words = REASONS[code] ?? `the gateway said "${code}"`

  return ` The gateway said why: ${words}.`
}
