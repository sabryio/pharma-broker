import type { Chat } from '@contract/contract'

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
