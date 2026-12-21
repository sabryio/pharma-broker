import { createFileRoute, Link } from '@tanstack/react-router'
import {
  AlertCircle,
  ChevronLeft,
  ChevronRight,
  Loader2,
} from 'lucide-react'
import {
  createColumnHelper,
  flexRender,
  getCoreRowModel,
  useReactTable,
} from '@tanstack/react-table'
import { useMemo, useState } from 'react'
import type { Offer } from '@/schema/offer-request'
import { groupLabel } from '@/lib/group-label'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { OFFER_FILTERS, statusLabel, type OfferStatus, type StatusFilter } from '@/lib/status'
import { Badge } from '@/components/ui/badge'
import { cn } from '@/lib/utils'
import { useOffers } from '@/hooks/use-offers-requests'

export const Route = createFileRoute('/offers')({
  component: Offers,
})

function Offers() {
  const [pagination, setPagination] = useState({ pageIndex: 0, pageSize: 10 })
  const [status, setStatus] = useState<StatusFilter<OfferStatus>>('all')

  const { data, isLoading, isError, error } = useOffers({
    limit: pagination.pageSize,
    offset: pagination.pageIndex * pagination.pageSize,
    status,
  })

  const offers = useMemo(() => data?.data || [], [data])
  const totalCount = data?.meta?.total || 0
  // Rows the server could not decode. The list shows what it could read and says which ones it
  // could not, with their ids, because a count with no way to reach the rows is a dead end.
  const unreadable = data?.unreadable ?? []
  const pageCount = Math.ceil(totalCount / pagination.pageSize)

  const columnHelper = createColumnHelper<Offer>()

  const columns = useMemo(
    () => [
      columnHelper.accessor('medication', {
        header: 'Medication Name',
        cell: (info) => {
          // Where the post was advertised, under the medicine: the same text arriving from three
          // groups is one post seen in three places, and "who is offering this" is the question.
          const groups = info.row.original.groups ?? []

          return (
            <div>
              <span className="font-medium text-foreground">{info.getValue()}</span>
              {groups.length > 0 && (
                <span className="mt-1 block text-xs text-muted-foreground">
                  seen in {groups.map(groupLabel).join(' · ')}
                </span>
              )}
            </div>
          )
        },
      }),
      columnHelper.display({
        id: 'matches',
        header: 'Matches',
        cell: () => (
          <Link to="/matches" className="text-sm text-teal underline-offset-4 hover:underline">
            see the pairs
          </Link>
        ),
      }),
      // What the post stated about how many, and the sentence it came from. A quantity is a fact the
      // shop wrote in the message, so it is shown rather than kept in a reading nobody opens - and the
      // matcher is never given it, because a decision that works does not need a factor nobody has
      // shown improves it.
      columnHelper.display({
        id: 'quantity',
        header: 'Quantity',
        cell: (info) => {
          const row = info.row.original
          const shown = [row.quantity, row.unit].filter(Boolean).join(' ')

          if (!shown) {
            return <span className="text-sm text-muted-foreground">not stated</span>
          }

          return (
            <div>
              <span className="font-medium text-foreground">{shown}</span>
              {row.quantity_text && (
                <span className="mt-1 block text-xs text-muted-foreground">“{row.quantity_text}”</span>
              )}
              {row.reading_source === 'fallback' && (
                <span className="mt-1 block text-xs text-amber">read without a model</span>
              )}
            </div>
          )
        },
      }),
      columnHelper.accessor('status', {
        header: 'Status',
        cell: (info) => {
          const status = info.getValue()
          return (
            <Badge
              variant="outline"
              className={cn(
                'font-medium',
                status === 'active'
                  ? 'border-emerald/50 text-emerald bg-emerald/10'
                  : status === 'matched'
                    ? 'border-teal/50 text-teal bg-teal/10'
                    : 'border-amber/50 text-amber bg-amber/10',
              )}
            >
              {statusLabel(status)}
            </Badge>
          )
        },
      }),
    ],
    [columnHelper],
  )

  // TanStack Table's hook is one React Compiler cannot analyse, so the compiler skips this
  // component. That is a property of the library, not of this file: the alternative is dropping the
  // table library or hand-writing the table's state, and neither buys anything on this screen. The
  // rule stays at error so the next incompatible import is a decision, not a default.
  // oxlint-disable-next-line react/incompatible-library
  const table = useReactTable({
    data: offers,
    columns,
    getCoreRowModel: getCoreRowModel(),
    manualPagination: true,
    pageCount,
    state: { pagination },
    onPaginationChange: setPagination,
  })

  return (
    <DashboardLayout>
      <div className="space-y-6">
        {/* Header */}
        <div className="flex items-center justify-between">
          <div>
            <h1 className="text-2xl font-bold text-foreground">
              Offers Management
            </h1>
            <p className="text-muted-foreground">
              Manage your medication offers
              {totalCount > 0 && (
                <span className="ml-2 text-teal">({totalCount} total)</span>
              )}
            </p>
          </div>
        </div>

        {unreadable.length > 0 && (
          <p className="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-sm text-destructive">
            {unreadable.length === 1
              ? '1 row could not be read and is not shown'
              : `${unreadable.length} rows could not be read and are not shown`}
            {' — '}
            {unreadable.length === 1 ? 'id' : 'ids'} {unreadable.join(', ')}. The rest of the list is
            unaffected.
          </p>
        )}

        {/* Filters */}
        <div className="flex items-center gap-3">
          {status === 'all' ? (
            <span className="px-1 text-sm text-muted-foreground">All statuses</span>
          ) : (
            <button
              onClick={() => {
                setStatus('all')
                setPagination((current) => ({ ...current, pageIndex: 0 }))
              }}
              className="px-3 py-2 rounded-lg bg-secondary text-sm text-muted-foreground hover:text-foreground transition-colors"
            >
              Show all statuses
            </button>
          )}
          {OFFER_FILTERS.map((choice) => (
            <button
              key={choice.value}
              onClick={() => {
                setStatus(choice.value)
                setPagination((current) => ({ ...current, pageIndex: 0 }))
              }}
              className={cn(
                'px-4 py-2 rounded-full text-sm font-medium transition-colors',
                status === choice.value
                  ? 'bg-teal text-primary-foreground'
                  : 'bg-secondary text-foreground hover:bg-secondary/80',
              )}
            >
              {choice.label}
            </button>
          ))}
        </div>

        {/* Table */}
        <div className="glass-card rounded-xl overflow-hidden">
          {isLoading ? (
            <div className="flex items-center justify-center h-64">
              <Loader2 className="w-8 h-8 text-teal animate-spin" />
            </div>
          ) : isError ? (
            <div className="flex flex-col items-center justify-center h-64 gap-3">
              <AlertCircle className="w-10 h-10 text-destructive" />
              <p className="text-muted-foreground">
                {error.message || 'Failed to load offers'}
              </p>
              <p className="text-xs text-muted-foreground">
                Make sure the server is running
              </p>
            </div>
          ) : offers.length === 0 ? (
            <div className="flex flex-col items-center justify-center h-64 gap-3">
              <p className="text-muted-foreground">No offers found</p>
            </div>
          ) : (
            <table className="w-full">
              <thead>
                {table.getHeaderGroups().map((headerGroup) => (
                  <tr key={headerGroup.id} className="border-b border-border">
                    {headerGroup.headers.map((header) => (
                      <th
                        key={header.id}
                        className="text-left px-6 py-4 text-sm font-medium text-muted-foreground"
                      >
                        {header.isPlaceholder
                          ? null
                          : flexRender(
                              header.column.columnDef.header,
                              header.getContext(),
                            )}
                      </th>
                    ))}
                  </tr>
                ))}
              </thead>
              <tbody>
                {table.getRowModel().rows.map((row, index) => (
                  <tr
                    key={row.id}
                    className={cn(
                      'border-b border-border/50 hover:bg-secondary/30 transition-colors animate-fade-in',
                    )}
                    style={{ animationDelay: `${index * 30}ms` }}
                  >
                    {row.getVisibleCells().map((cell) => (
                      <td key={cell.id} className="px-6 py-4 text-sm">
                        {flexRender(
                          cell.column.columnDef.cell,
                          cell.getContext(),
                        )}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          )}

          {/* Pagination */}
          {!isLoading && !isError && offers.length > 0 && (
            <div className="flex items-center justify-between px-6 py-4 border-t border-border">
              <div className="text-sm text-muted-foreground">
                {/* Counted from the rows actually shown, not from the page arithmetic: with one row
                    unreadable the old line said "5 of 5" above four rows, which is a claim the page
                    cannot keep. */}
                Showing {offers.length} of {totalCount}
                {unreadable.length > 0 && ` (${unreadable.length} could not be read)`}
              </div>
              <div className="flex items-center gap-2">
                <button
                  onClick={() => table.previousPage()}
                  disabled={!table.getCanPreviousPage()}
                  aria-label="Previous page"
                  title="Previous page"
                  className="p-2 rounded-lg bg-secondary text-foreground disabled:opacity-50 disabled:cursor-not-allowed hover:bg-secondary/80 transition-colors"
                >
                  <ChevronLeft className="w-4 h-4" />
                </button>
                <span className="text-sm text-muted-foreground px-2">
                  Page {pagination.pageIndex + 1} of {pageCount || 1}
                </span>
                <button
                  onClick={() => table.nextPage()}
                  disabled={!table.getCanNextPage()}
                  aria-label="Next page"
                  title="Next page"
                  className="p-2 rounded-lg bg-secondary text-foreground disabled:opacity-50 disabled:cursor-not-allowed hover:bg-secondary/80 transition-colors"
                >
                  <ChevronRight className="w-4 h-4" />
                </button>
              </div>
            </div>
          )}
        </div>
      </div>

    </DashboardLayout>
  )
}
