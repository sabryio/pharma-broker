import { contract } from './contract'

/**
 * The decisions recorded in this app, newest first. The server caps the list at its own limit; this
 * page shows what it is given rather than asking for a page it cannot page through.
 */
export async function getAuditEvents() {
  const answer = await contract().auditEvents.list({})

  // The ids the server could not read, so the page can name them rather than show a short feed.
  return { events: answer.data, unreadable: answer.unreadable }
}
