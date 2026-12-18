import { createFileRoute, Link } from '@tanstack/react-router'
import { AlertCircle, ArrowRightLeft, FileText, Loader2, MessageSquareText, Sparkles } from 'lucide-react'
import { ProgressRing } from '@/components/custom-ui/progress-ring'
import { StatCard } from '@/components/custom-ui/stat-card'
import { SeriesChart } from '@/components/dashboard/series-chart'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { useAuditEvents } from '@/hooks/use-audit-events'
import { useStats } from '@/hooks/use-stats'
import { describeAction, describeSubject } from '@/lib/audit'
import { formatDateTime } from '@/lib/format'

export const Route = createFileRoute('/')({
  component: Dashboard,
})

/**
 * What the shop holds, counted by the server.
 *
 * Every figure on this page comes from `GET /api/stats` or the audit feed. Nothing here is typed by
 * hand: a dashboard a shop owner reads is the last place to print a plausible number that nothing
 * computed, and a claim about system health ("all systems operational") is not made at all until
 * something actually answers for it.
 */
function Dashboard() {
  const { data: stats, isLoading, error } = useStats()
  const { data: feed } = useAuditEvents()
  const decisions = feed?.events

  const reviewed = (stats?.matches_confirmed ?? 0) + (stats?.matches_rejected ?? 0)
  const matchRate = reviewed === 0 ? null : Math.round(((stats?.matches_confirmed ?? 0) / reviewed) * 100)

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Dashboard</h1>
          <p className="text-muted-foreground">What this shop holds, and what still needs a person</p>
        </div>

        {isLoading && (
          <div className="flex items-center gap-2 text-muted-foreground">
            <Loader2 className="h-4 w-4 animate-spin" />
            Counting
          </div>
        )}

        {error && (
          <div className="flex items-center gap-2 rounded-lg border border-destructive/30 bg-destructive/10 p-4 text-destructive">
            <AlertCircle className="h-5 w-5" />
            <span>{error instanceof Error ? error.message : 'Could not read the counts'}</span>
          </div>
        )}

        {stats && (
          <>
            <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-4">
              <StatCard title="Offers" value={stats.offers} subtitle="Recorded from messages" icon={FileText} variant="teal" />
              <StatCard
                title="Requests"
                value={stats.requests}
                subtitle="Recorded from messages"
                icon={ArrowRightLeft}
                variant="amber"
              />
              <StatCard
                title="Matches awaiting review"
                value={stats.matches_pending}
                subtitle={`${stats.matches_confirmed} confirmed, ${stats.matches_rejected} rejected`}
                icon={Sparkles}
                variant="default"
              />
              <StatCard
                title="Messages not read yet"
                value={stats.messages_unread}
                subtitle={`of ${stats.messages} messages`}
                icon={MessageSquareText}
                variant="default"
              />
            </div>

            <div className="glass-card rounded-xl border border-border p-5">
              <div className="mb-3 flex items-baseline justify-between">
                <h2 className="text-sm font-medium text-muted-foreground">Offers and requests, last 14 days</h2>
                <span className="text-xs text-muted-foreground">Days as this shop counts them</span>
              </div>
              <SeriesChart days={stats.series.days} />
            </div>

            <div className="grid grid-cols-1 gap-6 lg:grid-cols-3">
              <div className="glass-card flex items-center justify-between rounded-xl border border-border p-5 lg:col-span-1">
                <div>
                  <span className="text-sm font-medium text-muted-foreground">Match rate</span>
                  <p className="mt-1 text-xs text-muted-foreground">
                    {matchRate === null
                      ? 'No match reviewed yet'
                      : `${stats.matches_confirmed} of ${reviewed} reviewed`}
                  </p>
                </div>
                {matchRate === null ? (
                  <div className="flex h-[90px] w-[90px] items-center justify-center rounded-full border border-dashed border-border text-center text-xs text-muted-foreground">
                    not
                    <br />
                    reviewed
                  </div>
                ) : (
                  <ProgressRing value={matchRate} size={90} strokeWidth={6} label="Match rate" />
                )}
              </div>

              <div className="glass-card rounded-xl border border-border p-5 lg:col-span-2">
                <div className="mb-3 flex items-center justify-between">
                  <h2 className="text-sm font-medium text-muted-foreground">Recent decisions</h2>
                  <Link to="/audit" className="text-xs text-teal hover:underline">
                    All of them
                  </Link>
                </div>

                {decisions && decisions.length === 0 && (
                  <p className="text-sm text-muted-foreground">
                    Nothing decided yet. Reviewing a match writes the first line here.
                  </p>
                )}

                <ul className="space-y-2">
                  {(decisions ?? []).slice(0, 5).map((decision) => (
                    <li key={decision.id} className="flex items-baseline justify-between gap-3 text-sm">
                      <span>
                        {describeAction(decision.action)}
                        <span className="ml-2 text-xs text-muted-foreground">
                          {describeSubject(decision.subject_type, decision.subject_id)}
                        </span>
                      </span>
                      <span className="whitespace-nowrap text-xs text-muted-foreground">
                        {decision.actor_name ?? 'the system'} · {formatDateTime(decision.created_at)}
                      </span>
                    </li>
                  ))}
                </ul>
              </div>
            </div>

            <p className="text-xs text-muted-foreground">
              Medications curated: {stats.medications}. Every count here is the server's own, from the same
              tables the lists read.
            </p>
          </>
        )}
      </div>
    </DashboardLayout>
  )
}
