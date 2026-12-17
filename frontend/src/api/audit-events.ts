import { contract } from './contract'

/**
 * The decisions recorded in this app, newest first. The server caps the list at its own limit; this
 * page shows what it is given rather than asking for a page it cannot page through.
 */
export async function getAuditEvents() {
  const answer = await contract().auditEvents.list({})

  return answer.data
}
