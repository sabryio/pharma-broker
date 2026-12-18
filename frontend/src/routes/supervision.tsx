import { createFileRoute, Link } from '@tanstack/react-router'
import { AlertCircle, Check, Loader2, X } from 'lucide-react'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { useAuditEvents } from '@/hooks/use-audit-events'
import { useStats } from '@/hooks/use-stats'
import { describeAction, describeSubject } from '@/lib/audit'
import { formatDateTime } from '@/lib/format'

export const Route = createFileRoute('/supervision')({
  component: Supervision,
})

/**
 * What this app decided, and who decided it.
 *
 * Rebuilt on the audit feed: the screen that used to live here read three endpoints that were never
 * built (stats, config, audit-log), so every panel errored. Everything on it now comes from
 * `GET /api/stats` and the audit feed - counts the server computes and decisions it recorded - and
 * nothing here claims to supervise a model that is not running. The AI health screen is where "is a
 * model configured" belongs, and it says so plainly.
 */
function Supervision() {
  const { data: stats, isLoading: counting, error: statsError } = useStats()
  const { data: feed, isLoading: reading, error: feedError } = useAuditEvents()
  const decisions = feed?.events

  const reviewed = (stats?.matches_confirmed ?? 0) + (stats?.matches_rejected ?? 0)
  const rate = reviewed === 0 ? null : Math.round(((stats?.matches_confirmed ?? 0) / reviewed) * 100)

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">AI Supervision</h1>
          <p className="text-muted-foreground">What the app decided, and who decided it</p>
        </div>

        {(counting || reading) && (
          <div className="flex items-center gap-2 text-muted-foreground">
            <Loader2 className="h-4 w-4 animate-spin" />
            Reading the record
          </div>
        )}

        {(statsError || feedError) && (
          <div className="flex items-center gap-2 rounded-lg border border-destructive/30 bg-destructive/10 p-4 text-destructive">
            <AlertCircle className="h-5 w-5" />
            <span>
              {(statsError ?? feedError) instanceof Error
                ? (statsError ?? feedError)!.message
                : 'Could not read the record'}
            </span>
          </div>
        )}

        {stats && (
          <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
            <div className="glass-card rounded-xl border border-border p-5">
              <p className="text-sm text-muted-foreground">Awaiting review</p>
              <p className="mt-1 text-3xl font-bold text-foreground">{stats.matches_pending}</p>
              <Link to="/review-queue" className="mt-2 inline-block text-xs text-teal hover:underline">
                Open the review queue
              </Link>
            </div>

            <div className="glass-card rounded-xl border border-border p-5">
              <p className="text-sm text-muted-foreground">Decisions made</p>
              <p className="mt-1 flex items-baseline gap-3 text-3xl font-bold text-foreground">
                {reviewed}
                <span className="text-sm font-normal text-muted-foreground">
                  <Check className="mr-1 inline h-3.5 w-3.5 text-teal" />
                  {stats.matches_confirmed}
                  <X className="ml-3 mr-1 inline h-3.5 w-3.5 text-destructive" />
                  {stats.matches_rejected}
                </span>
              </p>
              <p className="mt-2 text-xs text-muted-foreground">
                {rate === null ? 'No match reviewed yet' : `${rate}% of reviewed matches were confirmed`}
              </p>
            </div>

            <div className="glass-card rounded-xl border border-border p-5">
              <p className="text-sm text-muted-foreground">Recorded events</p>
              <p className="mt-1 text-3xl font-bold text-foreground">{decisions?.length ?? 0}</p>
              <Link to="/audit" className="mt-2 inline-block text-xs text-teal hover:underline">
                Read the whole feed
              </Link>
            </div>
          </div>
        )}

        <section className="space-y-3">
          <h2 className="text-lg font-semibold text-foreground">The last decisions</h2>

          {decisions && decisions.length === 0 && (
            <p className="text-sm text-muted-foreground">
              Nothing has been decided yet. Confirming or rejecting a match writes the first line here.
            </p>
          )}

          {decisions && decisions.length > 0 && (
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
                  {decisions.slice(0, 10).map((event) => (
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
                      <td className="px-4 py-3 text-muted-foreground">{event.detail ?? '—'}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </section>

        <p className="text-xs text-muted-foreground">
          Every figure here is counted by the server from the tables the lists read, and every line in
          the feed is a decision it recorded with the person who made it.
        </p>
      </div>
    </DashboardLayout>
  )
}
