import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, ChevronLeft, ChevronRight, Loader2, Play } from 'lucide-react'
import { useMemo, useState } from 'react'
import { toast } from 'sonner'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { useMatches, useReviewMatch, useRunMatcher } from '@/hooks/use-matches'
import { formatDateTime } from '@/lib/format'
import { statusLabel } from '@/lib/status'
import { pairingSentence } from '@/lib/unreadable'

// A stable empty list. `data?.matches ?? []` made a new array on every render, so the grouping memo
// below rebuilt on every render and its dependency list was decorative - the cost of a memo with
// none of the benefit.
const NO_MATCHES: NonNullable<ReturnType<typeof useMatches>['data']>['matches'] = []

export const Route = createFileRoute('/matches')({
  component: Matches,
})

const PER_PAGE = 20

/**
 * What a shop wrote about the medicine: its strength when the post named one.
 *
 * An absent value is the app's own dash, not an English sentence: the row is Arabic data and the
 * screens have no strings layer, so a sentence here would be the only English words in the row.
 */
function strength(concentration: string | null | undefined): string {
  return concentration ? concentration : '—'
}

/**
 * What the last run found, in words.
 *
 * The three answers are different problems and must not read the same: nothing was open to compare
 * (the window was empty), something was open and the model declined, or the model paired some. A
 * blank row would make all three look like a broken matcher.
 */
export function runSummary(added: number, considered: number, failed: number, refused = 0): string {
  if (failed > 0 && added === 0) {
    return `Could not ask the model about ${failed} ${failed === 1 ? 'post' : 'posts'}, so nothing was paired. The model is unreachable or refused the reply - this is not the model saying no.`
  }

  if (considered === 0 && refused > 0) {
    return `Nothing was offered to the model: ${refused} ${refused === 1 ? 'pair was' : 'pairs were'} between two different medications in the shop's dictionary, so ${refused === 1 ? 'it was' : 'they were'} ruled out before asking.`
  }

  if (considered === 0) {
    return 'Nothing was open to compare: there is no active offer or request on the other side yet.'
  }

  if (added === 0) {
    return `Nothing found yet: the model looked at ${considered} open ${considered === 1 ? 'post' : 'posts'} and paired none of them.`
  }

  const paired = `Paired ${added} ${added === 1 ? 'pairing' : 'pairings'} out of ${considered} open ${considered === 1 ? 'post' : 'posts'}.`

  return refused > 0
    ? `${paired} ${refused} ${refused === 1 ? 'pair was' : 'pairs were'} never offered: two different medications in the shop's dictionary.`
    : paired
}

function Matches() {
  const [page, setPage] = useState(1)
  const { data, isLoading, error } = useMatches({ page, perPage: PER_PAGE })
  const run = useRunMatcher()
  const review = useReviewMatch()
  const [lastRun, setLastRun] = useState<{
    added: number
    considered: number
    failed: number
    refused?: number
  } | null>(null)
  const [prices, setPrices] = useState<Record<number, string>>({})

  const matches = data?.matches ?? NO_MATCHES
  const lastPage = data?.lastPage ?? 1

  // What the server could not read, in one sentence that names the kind and the ids. A pairing whose
  // offer or request it could not read is still shown, so it is named under the side it lost rather
  // than counted as a pairing the reviewer cannot see.
  const unreadableSentence = data ? pairingSentence(data.unreadable, data.sidesUnreadable) : null

  // One post is one post, however many people it pairs with: the rows are grouped by the offer so a
  // shop sees one post with several pairings rather than several rows that look like duplicates.
  const groups = useMemo(() => {
    const byOffer = new Map<number, typeof matches>()
    for (const match of matches) {
      const key = match.offer_id
      byOffer.set(key, [...(byOffer.get(key) ?? []), match])
    }

    return [...byOffer.values()]
  }, [matches])

  const onRun = () => {
    run.mutate(undefined, {
      onSuccess: (result) => {
        setLastRun(result)
        toast.success(runSummary(result.added, result.considered, result.failed, result.refused ?? 0))
        setPage(1)
      },
      onError: (failure) => toast.error(failure instanceof Error ? failure.message : 'The matcher failed'),
    })
  }

  const savePrice = (id: number, status: 'confirmed' | 'rejected' | 'pending') => {
    const typed = (prices[id] ?? '').trim()

    review.mutate(
      { id, status, agreedPrice: typed === '' ? undefined : typed },
      {
        onSuccess: () => toast.success(typed === '' ? 'Saved: no price agreed yet' : `Agreed price saved: ${typed}`),
        onError: (failure) => toast.error(failure instanceof Error ? failure.message : 'Could not save the price'),
      },
    )
  }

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
            {lastRun && (
              <p className="mt-1 text-sm text-muted-foreground">
                {runSummary(lastRun.added, lastRun.considered, lastRun.failed, lastRun.refused ?? 0)}
              </p>
            )}
          </div>
          <Button onClick={onRun} disabled={run.isPending}>
            {run.isPending ? (
              <Loader2 className="mr-2 h-4 w-4 animate-spin" />
            ) : (
              <Play className="mr-2 h-4 w-4" />
            )}
            Run the matcher
          </Button>
        </div>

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
                {error instanceof Error ? error.message : 'Could not load the matches'}
              </p>
            </div>
          ) : matches.length === 0 ? (
            <div className="flex h-64 flex-col items-center justify-center gap-3 px-6 text-center">
              <p className="text-muted-foreground">
                Nothing found yet, and nothing is wrong.
              </p>
              <p className="max-w-xl text-sm text-muted-foreground">
                A pairing appears here in two steps: messages arrive and are read into offers and
                requests, then the matcher reads each open offer against the open requests and says
                which belong together. If the offers and requests lists are empty too, there is nothing
                to pair yet - send a message or wait for one.
              </p>
            </div>
          ) : (
            <table className="w-full">
              <thead>
                <tr className="border-b border-border">
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Offer</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Paired with</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Why</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Agreed price</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Status</th>
                </tr>
              </thead>
              <tbody>
                {groups.map((pairings) => {
                  const first = pairings[0]
                  const offer = first?.offer

                  return (
                    <tr key={first?.offer_id} className="border-b border-border/50 align-top">
                      <td className="px-6 py-4 text-sm font-medium text-foreground">
                        {offer
                          ? offer.medication_name
                          : data?.sidesUnreadable.offers.includes(first?.offer_id ?? -1)
                            ? `offer ${first?.offer_id} could not be read`
                            : 'the offer is gone'}
                        {offer && (
                          <span className="mt-1 block text-xs font-normal text-muted-foreground">
                            {strength(offer.concentration)}
                          </span>
                        )}
                        <span className="mt-1 block text-xs text-muted-foreground">
                          {pairings.length === 1 ? 'one pairing' : `${pairings.length} pairings`}
                        </span>
                      </td>
                      <td className="px-6 py-4 text-sm text-muted-foreground">
                        <ul className="space-y-2">
                          {pairings.map((match) => (
                            <li key={match.id}>
                              {match.request
                                ? `${match.request.medication_name} · ${strength(match.request.concentration)}`
                                : data?.sidesUnreadable.requests.includes(match.request_id)
                                  ? `request ${match.request_id} could not be read`
                                  : 'the request is gone'}
                            </li>
                          ))}
                        </ul>
                      </td>
                      <td className="px-6 py-4 text-sm text-muted-foreground">
                        <ul className="space-y-2">
                          {pairings.map((match) => (
                            <li key={match.id}>{match.reason ?? 'the model gave no reason'}</li>
                          ))}
                        </ul>
                      </td>
                      <td className="px-6 py-4 text-sm text-muted-foreground">
                        <ul className="space-y-2">
                          {pairings.map((match) => (
                            <li key={match.id} className="flex items-center gap-2">
                              <Input
                                className="h-8 w-28"
                                placeholder="—"
                                inputMode="decimal"
                                value={prices[match.id] ?? match.agreed_price ?? ''}
                                onChange={(event) =>
                                  setPrices((current) => ({ ...current, [match.id]: event.target.value }))
                                }
                              />
                              <Button size="sm" variant="outline" onClick={() => savePrice(match.id, match.status)}>
                                Save
                              </Button>
                            </li>
                          ))}
                        </ul>
                      </td>
                      <td className="px-6 py-4 text-sm text-muted-foreground">
                        <ul className="space-y-2">
                          {pairings.map((match) => (
                            <li key={match.id}>
                              {statusLabel(match.status)} · {formatDateTime(match.created_at)}
                            </li>
                          ))}
                        </ul>
                      </td>
                    </tr>
                  )
                })}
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
