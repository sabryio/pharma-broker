import { contract } from './contract'

/**
 * A conversation as the server knows it: the JID, the kind, the name whatsclaw had when the message
 * arrived, and when this shop first saw it.
 *
 * Member counts, message counts, monitoring and parsing flags are not here because nothing computes
 * them yet. They are facts to build, not figures to print.
 */
export interface ChatGroup {
  id: number
  jid: string
  kind: 'direct' | 'group'
  name: string
  firstSeen: string
}

export interface ChatGroupPage {
  groups: ChatGroup[]
  total: number
}

/** The conversations this shop has read messages from, newest first. */
export async function getGroups(page = 1, perPage = 50): Promise<ChatGroupPage> {
  const result = await contract().groups.list({ page, per_page: perPage })

  return {
    total: result.total,
    groups: result.data.map((row) => ({
      id: row.id,
      jid: row.jid,
      kind: row.kind === 'group' ? 'group' : 'direct',
      name: row.name ?? row.jid,
      firstSeen: row.created_at,
    })),
  }
}
