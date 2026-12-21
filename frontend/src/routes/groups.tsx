import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, Loader2, MessageCircle, RefreshCw, Users } from 'lucide-react'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { Button } from '@/components/ui/button'
import { useGroups, useSyncGroups } from '@/hooks/use-groups'
import { rowsSentence } from '@/lib/unreadable'
import { formatDateTime } from '@/lib/format'
import { groupKindLabel } from '@/lib/status'

export const Route = createFileRoute('/groups')({
  component: Groups,
})

function Groups() {
  const { data, isLoading, error } = useGroups()
  const groups = data?.groups ?? []
  const sync = useSyncGroups()
  const result = sync.data

  // A conversation the server could not read is named, not dropped.
  const unreadableSentence = rowsSentence(data?.unreadable ?? [], 'group', 'groups')

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div className="flex flex-wrap items-start justify-between gap-3">
          <div>
            <h1 className="text-2xl font-bold text-foreground">Groups</h1>
            <p className="text-muted-foreground">
              The conversations this shop reads
              {data && data.total > 0 && (
                <span className="ml-2 text-teal">({data.total} total)</span>
              )}
            </p>
          </div>
          {/* A group renamed in WhatsApp keeps the name it had when its first message arrived, on
              purpose: an old message must not claim it came from a group called something else. This
              asks the gateway what the groups are called now and corrects only the names that changed. */}
          <Button variant="outline" onClick={() => sync.mutate()} disabled={sync.isPending}>
            {sync.isPending ? (
              <Loader2 className="mr-2 h-4 w-4 animate-spin" />
            ) : (
              <RefreshCw className="mr-2 h-4 w-4" />
            )}
            Sync from WhatsApp
          </Button>
        </div>

        {sync.isError && (
          <div className="glass-card rounded-xl border-destructive/50 p-4">
            <p className="text-sm text-muted-foreground">
              {sync.error instanceof Error ? sync.error.message : 'The sync could not run.'}
            </p>
          </div>
        )}

        {/* What the sync found, said out loud. A sync that quietly corrects six names and reports
            nothing is a sync nobody can tell ran. */}
        {result && !result.asked && (
          <div className="glass-card rounded-xl p-4">
            <p className="text-sm text-muted-foreground">{result.reason ?? 'The gateway did not answer.'}</p>
          </div>
        )}

        {result?.asked && (
          <div className="glass-card space-y-3 rounded-xl p-4">
            <p className="text-sm text-foreground">
              {result.on_session ?? 0} group{(result.on_session ?? 0) === 1 ? '' : 's'} on the session
              {' · '}
              {result.renamed ?? 0} renamed
              {' · '}
              {result.unchanged ?? 0} unchanged
              {(result.unknown_name ?? 0) > 0 && ` · ${result.unknown_name} with no name from the gateway`}
              {(result.not_read_yet ?? 0) > 0 && ` · ${result.not_read_yet} with no messages here yet`}
              {(result.not_on_session ?? 0) > 0 && ` · ${result.not_on_session} here but not on the session`}
            </p>

            {(result.changes ?? []).some((change) => change.kind === 'renamed') && (
              <ul className="space-y-1 text-sm text-muted-foreground">
                {(result.changes ?? [])
                  .filter((change) => change.kind === 'renamed')
                  .map((change) => (
                    <li key={change.jid}>
                      Renamed: {change.from ?? 'no name'} → {change.to}
                    </li>
                  ))}
              </ul>
            )}

            {(result.changes ?? []).some((change) => change.kind === 'not_on_session') && (
              <ul className="space-y-1 text-xs text-muted-foreground">
                {(result.changes ?? [])
                  .filter((change) => change.kind === 'not_on_session')
                  .map((change) => (
                    <li key={change.jid}>
                      {change.jid} is here but the gateway did not list it - nothing was removed.
                    </li>
                  ))}
              </ul>
            )}

            {/* A count and never a roster: the gateway reports how many members a group has and not
                who they are, so there is no column here where a list of names would go. */}
            <div className="overflow-hidden rounded-lg border border-border">
              <table className="w-full">
                <thead>
                  <tr className="border-b border-border">
                    <th className="px-4 py-2 text-left text-xs font-medium text-muted-foreground">
                      Group, as the gateway names it now
                    </th>
                    <th className="px-4 py-2 text-left text-xs font-medium text-muted-foreground">Kind</th>
                    <th className="px-4 py-2 text-left text-xs font-medium text-muted-foreground">Members</th>
                  </tr>
                </thead>
                <tbody>
                  {(result.groups ?? []).map((group) => (
                    <tr key={group.jid} className="border-b border-border/50 last:border-0">
                      <td className="px-4 py-2 text-sm text-foreground">
                        {group.subject ?? <span className="text-muted-foreground">no name from the gateway</span>}
                      </td>
                      <td className="px-4 py-2 text-sm text-muted-foreground">{groupKindLabel(group.kind ?? 'group')}</td>
                      <td className="px-4 py-2 text-sm text-muted-foreground">
                        {group.participant_count ?? 'not stated'}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        )}

        {/* A conversation the server could not read is named, not dropped. */}
        {unreadableSentence && (
          <div className="glass-card rounded-xl border-destructive/50 p-4">
            <p className="text-sm text-muted-foreground">{unreadableSentence}</p>
          </div>
        )}

        <div className="glass-card overflow-hidden rounded-xl">
          {isLoading ? (
            <div className="flex h-64 items-center justify-center">
              <Loader2 className="h-8 w-8 animate-spin text-teal" />
            </div>
          ) : error ? (
            <div className="flex h-64 flex-col items-center justify-center gap-3">
              <AlertCircle className="h-10 w-10 text-destructive" />
              <p className="text-muted-foreground">
                {error instanceof Error ? error.message : 'Could not load the groups'}
              </p>
            </div>
          ) : groups.length === 0 ? (
            <div className="flex h-64 flex-col items-center justify-center gap-3">
              <p className="text-muted-foreground">
                No conversation has been read yet. Groups appear here as messages arrive.
              </p>
            </div>
          ) : (
            <table className="w-full">
              <thead>
                <tr className="border-b border-border">
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">
                    Group
                  </th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">
                    Kind
                  </th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">
                    JID
                  </th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">
                    First seen
                  </th>
                </tr>
              </thead>
              <tbody>
                {groups.map((group) => (
                  <tr
                    key={group.id}
                    className="border-b border-border/50 transition-colors hover:bg-secondary/30"
                  >
                    <td className="px-6 py-4 text-sm font-medium text-foreground">
                      {group.name ?? group.jid}
                    </td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">
                      <span className="inline-flex items-center gap-2">
                        {group.kind === 'group' ? (
                          <Users className="h-4 w-4 text-teal" />
                        ) : (
                          <MessageCircle className="h-4 w-4 text-amber" />
                        )}
                        {groupKindLabel(group.kind)}
                      </span>
                    </td>
                    <td className="px-6 py-4 font-mono text-xs text-muted-foreground">
                      {group.jid}
                    </td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">
                      {formatDateTime(group.created_at)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>
      </div>
    </DashboardLayout>
  )
}
