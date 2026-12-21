import { createFileRoute, Link } from '@tanstack/react-router'
import { groupLabel } from '@/lib/group-label'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { REQUEST_FILTERS, statusLabel, type RequestStatus, type StatusFilter } from '@/lib/status'
import { Badge } from '@/components/ui/badge'
import {
  ChevronLeft,
  ChevronRight,
  Loader2,
  AlertCircle,
} from 'lucide-react'
import { cn } from '@/lib/utils'
import { useRequests } from '@/hooks/use-offers-requests'
import { useState, useMemo } from 'react'
import {
  useReactTable,
  getCoreRowModel,
  flexRender,
  createColumnHelper,
} from '@tanstack/react-table'
import type { Request } from '@/schema/offer-request'

export const Route = createFileRoute('/requests')({
  component: Requests,
})

function Requests() {
  const [pagination, setPagination] = useState({ pageIndex: 0, pageSize: 10 })
  const [status, setStatus] = useState<StatusFilter<RequestStatus>>('all')

  const { data, isLoading, isError, error } = useRequests({
    limit: pagination.pageSize,
    offset: pagination.pageIndex * pagination.pageSize,
    status,
  })

  const requests = useMemo(() => data?.data || [], [data])
  const totalCount = data?.meta?.total || 0
  const pageCount = Math.ceil(totalCount / pagination.pageSize)

  const columnHelper = createColumnHelper<Request>()

  const columns = useMemo(
    () => [
      columnHelper.accessor('medication', {
        header: 'Medication Needed',
        cell: (info) => {
          // The same request posted in three groups is one request seen in three places.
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
          const status = info.getValue() as RequestStatus
          return (
            <Badge
              variant="outline"
              className={cn(
                'font-medium',
                status === 'active'
                  ? 'border-amber/50 text-amber bg-amber/10'
                  : status === 'matched'
                    ? 'border-teal/50 text-teal bg-teal/10'
                    : 'border-muted-foreground/50 text-muted-foreground bg-muted/10',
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
    data: requests,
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
              Requests Management
            </h1>
            <p className="text-muted-foreground">
              Track and manage medication requests
              {totalCount > 0 && (
                <span className="ml-2 text-amber">({totalCount} total)</span>
              )}
            </p>
          </div>
        </div>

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
          {REQUEST_FILTERS.map((choice) => (
            <button
              key={choice.value}
              onClick={() => {
                setStatus(choice.value)
                setPagination((current) => ({ ...current, pageIndex: 0 }))
              }}
              className={cn(
                'px-4 py-2 rounded-full text-sm font-medium transition-colors',
                status === choice.value
                  ? 'bg-amber text-primary-foreground'
                  : 'bg-secondary text-foreground hover:bg-secondary/80',
              )}
            >
              {choice.label}
            </button>
          ))}
        </div>

        {/* A row the server could not read is named, not dropped: a list that quietly returns nine of
            ten is the same lie as one that returns none. */}
        {(data?.unreadable?.length ?? 0) > 0 && (
          <div className="glass-card rounded-xl border-destructive/50 p-4">
            <p className="text-sm text-muted-foreground">
              {data?.unreadable?.length} {data?.unreadable?.length === 1 ? 'row' : 'rows'} could not be
              read and {data?.unreadable?.length === 1 ? 'is' : 'are'} not shown. The rest of the list is
              unaffected. The ids are {data?.unreadable?.join(', ')}.
            </p>
          </div>
        )}

        {/* Table */}
        <div className="glass-card rounded-xl overflow-hidden">
          {isLoading ? (
            <div className="flex items-center justify-center h-64">
              <Loader2 className="w-8 h-8 text-amber animate-spin" />
            </div>
          ) : isError ? (
            <div className="flex flex-col items-center justify-center h-64 gap-3">
              <AlertCircle className="w-10 h-10 text-destructive" />
              <p className="text-muted-foreground">
                {error?.message || 'Failed to load requests'}
              </p>
              <p className="text-xs text-muted-foreground">
                Make sure the server is running
              </p>
            </div>
          ) : requests.length === 0 ? (
            <div className="flex flex-col items-center justify-center h-64 gap-3">
              <p className="text-muted-foreground">No requests found</p>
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
          {!isLoading && !isError && requests.length > 0 && (
            <div className="flex items-center justify-between px-6 py-4 border-t border-border">
              <div className="text-sm text-muted-foreground">
                Showing {requests.length} of {totalCount}
                {(data?.unreadable?.length ?? 0) > 0 &&
                  ` (${data?.unreadable?.length} could not be read)`}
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
