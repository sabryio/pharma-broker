/**
 * What to say about the shop's WhatsApp session, on every screen, in one line.
 *
 * Three different situations reach a screen and they need different words, because they need
 * different people: a session that is signed out is somebody picking up the phone, a gateway that is
 * not answering is the box or the network, and a server with no session linked at all is whoever
 * installed it. One sentence for all three is how a shopkeeper learns to stop reading the strip.
 *
 * The other half is certainty. A stored fact carries when it was recorded, and a disconnect from six
 * hours ago is a fact about six hours ago - not about now. So the line always says how old it is, and
 * it says "last heard" rather than "is" whenever what is being reported came from the gateway rather
 * than from an answer to a question just asked.
 */

/** The parts of `GET /api/session` this line reads. */
export interface SessionFacts {
  configured: boolean
  status: string
  reason?: string | null
  since?: string | null
  source?: string | null
}

/** Words for the reason the gateway gave, in the reader's language rather than its codes. */
const REASONS: Record<string, string> = {
  logged_out: 'the phone signed out of WhatsApp',
  account_locked: 'the account is locked',
  temp_banned: 'the account is temporarily banned',
  credentials_expired: "the session's credentials expired",
  client_outdated: 'the WhatsApp client is out of date',
  connect_failed: 'the connection failed',
  connection_lost: 'the connection dropped',
}

/** How old a recorded fact is, in words. */
export function ageWords(iso: string | null | undefined, now: number): string {
  const at = iso ? Date.parse(iso) : Number.NaN

  if (Number.isNaN(at)) {
    return ''
  }

  const minutes = Math.max(0, Math.round((now - at) / 60000))

  if (minutes < 1) {
    return 'just now'
  }

  if (minutes === 1) {
    return 'a minute ago'
  }

  if (minutes < 60) {
    return `${minutes} minutes ago`
  }

  const hours = Math.round(minutes / 60)

  return hours === 1 ? 'an hour ago' : `${hours} hours ago`
}

/**
 * The line to show, or `null` when there is nothing wrong to say.
 *
 * `null` also covers "we have not asked yet": a caller with no answer must render nothing, because a
 * strip that treats a missing answer as a dropped session flashes a red bar on every page load, and a
 * false alarm on every navigation is worse than the silence it replaces.
 */
export function sessionNotice(facts: SessionFacts | undefined, now: number): string | null {
  if (!facts) {
    return null
  }

  if (!facts.configured) {
    return 'Replies are off: no WhatsApp session is linked on this server. Whoever installed it has to link one, and then this goes away.'
  }

  const age = ageWords(facts.since, now)
  const when = age ? ` (${age})` : ''

  // The gateway did not answer. Nobody knows what the session is doing, and that is a different
  // person to call than a session that is signed out.
  if (facts.status === 'unreachable') {
    return `The WhatsApp gateway is not answering, so nothing can be sent or received${when}. This is the gateway or the network, not a setting in this app.`
  }

  if (facts.status === 'connected') {
    return null
  }

  const reason = facts.reason?.trim() ? (REASONS[facts.reason.trim()] ?? `the gateway said "${facts.reason.trim()}"`) : ''

  // What the gateway told us is a report of the past; a probe is an answer about now. The sentence
  // says which, so a disconnect recorded six hours ago does not read as certain about this minute.
  const heard = facts.source === 'probe' ? 'is' : 'was last heard'
  const detail = reason ? `, because ${reason}` : ''

  return `The WhatsApp session ${heard} ${facts.status}${detail}${when}. Nothing can be sent until it connects again.`
}
