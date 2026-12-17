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
