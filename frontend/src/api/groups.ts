import type { Chat, GroupSyncResult } from '@contract/contract'

import { contract } from './contract'

/**
 * The conversations this shop has read messages from, as the server answers them.
 *
 * Member counts, message counts, monitoring and parsing flags are not here because nothing computes
 * them yet. They are facts to build, not figures to print.
 */
export async function getGroups(
  page = 1,
  perPage = 50,
): Promise<{ groups: Chat[]; total: number; unreadable: number[] }> {
  const result = await contract().groups.list({ page, per_page: perPage })

  return { groups: result.data, total: result.total, unreadable: result.unreadable }
}

/**
 * Ask the gateway what its groups are called now.
 *
 * Writes only the names that changed, so pressing it twice changes nothing the second time. A gateway
 * that does not answer comes back with `asked: false` and a sentence, not an error: the gateway being
 * down is a fact about the gateway, and a sync screen that fails silently would read as "no groups".
 */
export async function syncGroups(): Promise<GroupSyncResult> {
  return contract().groups.sync()
}
