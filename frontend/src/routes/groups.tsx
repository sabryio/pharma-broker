import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, Loader2, MessageCircle, Users } from 'lucide-react'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { useGroups } from '@/hooks/use-groups'
import { rowsSentence } from '@/lib/unreadable'
import { formatDateTime } from '@/lib/format'
import { groupKindLabel } from '@/lib/status'

export const Route = createFileRoute('/groups')({
  component: Groups,
})

function Groups() {
  const { data, isLoading, error } = useGroups()
  const groups = data?.groups ?? []

  // A conversation the server could not read is named, not dropped.
  const unreadableSentence = rowsSentence(data?.unreadable ?? [], 'group', 'groups')

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Groups</h1>
          <p className="text-muted-foreground">
            The conversations this shop reads
            {data && data.total > 0 && (
              <span className="ml-2 text-teal">({data.total} total)</span>
            )}
          </p>
        </div>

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
