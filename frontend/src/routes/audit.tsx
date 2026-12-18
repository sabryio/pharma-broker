import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, Loader2 } from 'lucide-react'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { useAuditEvents } from '@/hooks/use-audit-events'
import { rowsSentence } from '@/lib/unreadable'
import { describeAction, describeSubject } from '@/lib/audit'
import { formatDateTime } from '@/lib/format'

export const Route = createFileRoute('/audit')({
  component: Audit,
})

/**
 * The audit feed: what people decided in this app, and when. It shows only what the server recorded,
 * so an empty list means nothing has been recorded yet rather than nothing having happened.
 */
function Audit() {
  const { data: page, isLoading, error } = useAuditEvents()
  const events = page?.events

  // An event the server could not read is named, not dropped from the record.
  const unreadableSentence = rowsSentence(page?.unreadable ?? [], 'event', 'events')

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Audit</h1>
          <p className="text-muted-foreground">
            Every decision this app recorded, newest first
            {events && events.length > 0 && <span className="ml-2 text-teal">({events.length})</span>}
          </p>
        </div>

        {/* An event the server could not read is named, not dropped from the record. */}
        {unreadableSentence && (
          <div className="glass-card rounded-xl border-destructive/50 p-4">
            <p className="text-sm text-muted-foreground">{unreadableSentence}</p>
          </div>
        )}

        {isLoading && (
          <div className="flex items-center gap-2 text-muted-foreground">
            <Loader2 className="h-4 w-4 animate-spin" />
            Loading the audit feed
          </div>
        )}

        {error && (
          <div className="flex items-center gap-2 rounded-lg border border-destructive/30 bg-destructive/10 p-4 text-destructive">
            <AlertCircle className="h-5 w-5" />
            <span>{error instanceof Error ? error.message : 'Could not read the audit feed'}</span>
          </div>
        )}

        {events && events.length === 0 && (
          <div className="rounded-lg border border-border bg-card p-8 text-center text-muted-foreground">
            Nothing recorded yet. Confirming or rejecting a match writes the first line here.
          </div>
        )}

        {events && events.length > 0 && (
          <div className="overflow-hidden rounded-lg border border-border bg-card">
            <table className="w-full text-sm">
              <thead className="border-b border-border bg-muted/50 text-left text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-medium">When</th>
                  <th className="px-4 py-3 font-medium">Who</th>
                  <th className="px-4 py-3 font-medium">What</th>
                  <th className="px-4 py-3 font-medium">Note</th>
                </tr>
              </thead>
              <tbody>
                {events.map((event) => (
                  <tr key={event.id} className="border-b border-border/50 last:border-0">
                    <td className="whitespace-nowrap px-4 py-3 text-muted-foreground">
                      {formatDateTime(event.created_at)}
                    </td>
                    <td className="px-4 py-3">
                      {event.actor_name ?? <span className="text-muted-foreground">the system</span>}
                    </td>
                    <td className="px-4 py-3">
                      <div>{describeAction(event.action)}</div>
                      <div className="text-xs text-muted-foreground">
                        {describeSubject(event.subject_type, event.subject_id)}
                      </div>
                    </td>
                    <td className="px-4 py-3 text-muted-foreground">{event.detail ?? '-'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </DashboardLayout>
  )
}
