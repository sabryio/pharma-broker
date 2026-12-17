import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, ChevronLeft, ChevronRight, Loader2 } from 'lucide-react'
import { useState } from 'react'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { Button } from '@/components/ui/button'
import { useMatches } from '@/hooks/use-matches'
import { formatDateTime } from '@/lib/format'
import { statusLabel } from '@/lib/status'

export const Route = createFileRoute('/matches')({
  component: Matches,
})

const PER_PAGE = 20

/** What a shop wrote about the medicine: its strength when the post named one. */
function strength(concentration: string | null | undefined): string {
  return concentration ? concentration : 'no strength written'
}


function Matches() {
  const [page, setPage] = useState(1)
  const { data, isLoading, error } = useMatches({ page, perPage: PER_PAGE })

  const matches = data?.matches ?? []
  const lastPage = data?.lastPage ?? 1

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div className="flex items-start justify-between gap-4">
          <div>
            <h1 className="text-2xl font-bold text-foreground">Matches</h1>
            <p className="text-muted-foreground">
              Offers and requests the model has paired, with the reason it gave
              {data && data.total > 0 && <span className="ml-2 text-teal">({data.total} total)</span>}
            </p>
          </div>
        </div>

        <div className="glass-card overflow-hidden rounded-xl">
          {isLoading ? (
            <div className="flex h-64 items-center justify-center">
              <Loader2 className="h-8 w-8 animate-spin text-teal" />
            </div>
          ) : error ? (
            <div className="flex h-64 flex-col items-center justify-center gap-3">
              <AlertCircle className="h-10 w-10 text-destructive" />
              <p className="text-muted-foreground">
                {error instanceof Error ? error.message : 'Could not load the matches'}
              </p>
            </div>
          ) : matches.length === 0 ? (
            <div className="flex h-64 flex-col items-center justify-center gap-3 px-6 text-center">
              <p className="text-muted-foreground">
                No pairing exists yet. Run the matcher and it pairs every active offer with every
                active request whose medication name is the same string.
              </p>
            </div>
          ) : (
            <table className="w-full">
              <thead>
                <tr className="border-b border-border">
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Medication</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Offer</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Request</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Score</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Status</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Paired</th>
                </tr>
              </thead>
              <tbody>
                {matches.map((match) => (
                  <tr
                    key={match.id}
                    className="border-b border-border/50 transition-colors hover:bg-secondary/30"
                  >
                    <td className="px-6 py-4 text-sm font-medium text-foreground">
                      {match.offer?.medication_name ?? match.request?.medication_name ?? '—'}
                    </td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">
                      {match.offer
                        ? strength(match.offer.concentration)
                        : 'the offer is gone'}
                    </td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">
                      {match.request
                        ? strength(match.request.concentration)
                        : 'the request is gone'}
                    </td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">{match.reason ?? '—'}</td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">{statusLabel(match.status)}</td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">
                      {formatDateTime(match.created_at)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </div>

        {lastPage > 1 && (
          <div className="flex items-center justify-between">
            <Button variant="outline" onClick={() => setPage((p) => Math.max(1, p - 1))} disabled={page <= 1}>
              <ChevronLeft className="mr-2 h-4 w-4" />
              Previous
            </Button>
            <span className="text-sm text-muted-foreground">
              Page {data?.currentPage ?? page} of {lastPage}
            </span>
            <Button
              variant="outline"
              onClick={() => setPage((p) => Math.min(lastPage, p + 1))}
              disabled={page >= lastPage}
            >
              Next
              <ChevronRight className="ml-2 h-4 w-4" />
            </Button>
          </div>
        )}
      </div>
    </DashboardLayout>
  )
}
