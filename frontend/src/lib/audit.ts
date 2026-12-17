/**
 * The words for a recorded action.
 *
 * The server writes a code, so the screen needs one place that turns codes into sentences. An action
 * with no words here is shown as its code rather than hidden: a decision the screen cannot name is
 * still a decision someone made, and swallowing it would be worse than reading "match.pending".
 */
const WORDS: Record<string, string> = {
  'match.confirmed': 'Confirmed a match',
  'match.rejected': 'Rejected a match',
  'match.pending': 'Returned a match to the queue',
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
  medication: 'Medication',
  priority_medication: 'Priority medication',
}

export function describeSubject(type: string, id: number): string {
  return `${SUBJECTS[type] ?? type} #${id}`
}
