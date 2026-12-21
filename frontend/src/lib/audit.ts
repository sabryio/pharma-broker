/**
 * The words for a recorded decision.
 *
 * The server writes a code, so the screen needs one place that turns codes into sentences. An action
 * with no words here is shown as its code rather than hidden: a decision the screen cannot name is
 * still a decision someone made, and swallowing it would be worse than reading "match.pending".
 *
 * The words are the shopkeeper's, not the developer's: "Stopped prioritising Medication #12", not
 * "priority.removed master_medication #12". The detail the server recorded is woven into that
 * sentence, because a key and a value side by side in a table is a record for the person who wrote
 * the code and not for the person who has to answer for the decision a year later.
 *
 * `__tests__/audit.test.ts` reads the server's own `audit::record` call sites and fails when a code
 * the server writes has no words here, so this file cannot quietly fall behind the server.
 */
const WORDS: Record<string, string> = {
  'match.confirmed': 'Confirmed a match',
  'match.rejected': 'Rejected a match',
  'match.pending': 'Returned a match to the queue',
  'offer.reclassified': 'Moved an offer into requests',
  'request.reclassified': 'Moved a request into offers',
  'medication.created': 'Added a medication to the catalogue',
  'medication.renamed': 'Renamed a medication',
  'medication.alias_added': 'Added another spelling of a medication',
  'priority.added': 'Started prioritising a medication',
  'priority.removed': 'Stopped prioritising a medication',
  'message.deleted': 'Deleted a message',
}

export function describeAction(action: string): string {
  return WORDS[action] ?? action
}

/**
 * What the decision was about, named rather than coded: "Match #2", not "match #2" and not a bare id.
 * A subject the screen has no name for is shown as its type, for the same reason as an unlabelled
 * action: it is a decision, and hiding it would be worse than reading the code.
 */
const SUBJECTS: Record<string, string> = {
  match: 'Match',
  master_medication: 'Medication',
  offer: 'Offer',
  request: 'Request',
  message: 'Message',
}

export function describeSubject(type: string, id: number): string {
  return `${SUBJECTS[type] ?? type} #${id}`
}

/** One recorded decision, in the shape the feed receives it. */
export interface RecordedEvent {
  action: string
  subject_type: string
  subject_id: number
  detail?: string | null
}

/**
 * The whole decision as one sentence.
 *
 * The detail is prose the server wrote for a reason ("X → Y", "prioritised from the beginning",
 * "from chat …, gateway id …: \"…\""), so it is read here rather than printed beside the subject.
 * Each case reads the shape its own action writes and falls back to appending the detail unchanged
 * when the shape is not what it expected - a record the screen cannot phrase is still shown, never
 * dropped and never guessed at.
 */
export function describeEvent(event: RecordedEvent): string {
  const subject = describeSubject(event.subject_type, event.subject_id)
  const detail = (event.detail ?? '').trim()

  switch (event.action) {
    case 'medication.created':
      return detail
        ? `Added ${subject} to the catalogue as "${detail}"`
        : `Added ${subject} to the catalogue`

    case 'medication.renamed': {
      const [from, to] = detail.split(' → ')

      if (from && to) {
        return `Renamed ${subject} from "${from}" to "${to}"`
      }

      // A rename that only moved the form leaves the name alone, and "X → X" would read as a mistake.
      const formChanged = detail.match(/^(.*) \(form changed\)$/)

      if (formChanged) {
        return `Changed the form of ${subject}, still called "${formChanged[1]}"`
      }

      return `Renamed ${subject}${detail ? `: ${detail}` : ''}`
    }

    case 'medication.alias_added':
      return detail
        ? `Added "${detail}" as another spelling of ${subject}`
        : `Added another spelling of ${subject}`

    case 'priority.added': {
      const from = detail.match(/^prioritised from (.+)$/)

      if (from?.[1] === 'the beginning') {
        return `Started prioritising ${subject}, from the beginning of the record`
      }

      if (from) {
        return `Started prioritising ${subject} from ${from[1]}`
      }

      return `Started prioritising ${subject}${detail ? `: ${detail}` : ''}`
    }

    case 'priority.removed':
      return `Stopped prioritising ${subject}`

    case 'message.deleted':
      // The detail already opens with where the message came from, because the row is gone.
      return detail ? `Deleted a message ${detail}` : `Deleted ${subject}`

    case 'offer.reclassified':
    case 'request.reclassified': {
      const moved = detail.match(/^moved to (request|offer) #(\d+), (\d+) pairing\(s\) removed$/)

      if (moved) {
        const into = moved[1] === 'request' ? 'Request' : 'Offer'
        const count = Number(moved[3])
        const pairings = count === 0 ? 'no pairings' : count === 1 ? '1 pairing' : `${count} pairings`

        return `Moved ${subject} to ${into} #${moved[2]}, dropping ${pairings}`
      }

      return `${describeAction(event.action)}, ${subject}${detail ? `: ${detail}` : ''}`
    }

    case 'match.confirmed':
    case 'match.rejected':
    case 'match.pending': {
      const verb =
        event.action === 'match.confirmed'
          ? 'Confirmed'
          : event.action === 'match.rejected'
            ? 'Rejected'
            : 'Returned to the queue'

      return detail ? `${verb} ${subject} with the note "${detail}"` : `${verb} ${subject}`
    }

    default:
      return `${describeAction(event.action)}, ${subject}${detail ? `: ${detail}` : ''}`
  }
}
