// Filter Toolbar Component for Raw Messages
import { useEffect, useRef, useState } from 'react'
import { useForm, useStore } from '@tanstack/react-form'
import { format } from 'date-fns'
import { Input } from '@/components/ui/input'
import { Button } from '@/components/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@/components/ui/popover'
import { Calendar } from '@/components/ui/calendar'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import { Search, X, CalendarIcon, RefreshCw, Zap } from 'lucide-react'
import { cn } from '@/lib/utils'
import type { RawMessageFilters, ProcessingStatus } from './types'
import { defaultFilters } from './types'
import { MessageFilter as messageFilterSchema } from '@contract/contract'
import { firstIssue } from '@/lib/form'

/**
 * The toolbar's own shape, in the shape the contract declares for `GET /api/messages`.
 *
 * The validator is the contract's own schema rather than a second copy of the rules: a filter the
 * server would refuse should be refused here, where the person can still see which control caused it.
 */
function asQuery(values: RawMessageFilters) {
  return {
    search: values.search || undefined,
    status: values.status,
    from: values.startDate || undefined,
    to: values.endDate || undefined,
    sort: values.sortOrder,
  }
}

interface FilterToolbarProps {
  filters: RawMessageFilters
  onFiltersChange: (filters: RawMessageFilters) => void
  onRefresh: () => void
  isRefreshing: boolean
  totalCount: number
  onAutoReprocess?: () => void
  isAutoReprocessing?: boolean
}

export function FilterToolbar({
  filters,
  onFiltersChange,
  onRefresh,
  isRefreshing,
  totalCount,
  onAutoReprocess,
  isAutoReprocessing = false,
}: FilterToolbarProps) {
  const [startDateOpen, setStartDateOpen] = useState(false)
  const [endDateOpen, setEndDateOpen] = useState(false)

  // The form owns what is typed; the page still owns what is asked for. Every field change flows out
  // through `onFiltersChange` once, and a change made on the page (a reset, a sort) flows back in.
  const form = useForm({
    defaultValues: filters,
    validators: {
      // `onMount` as well as `onChange`: filters can arrive already inverted, and a toolbar that only
      // says so after someone touches a control has already shown the wrong range as accepted.
      onMount: ({ value }) => firstIssue(messageFilterSchema, asQuery(value)),
      onChange: ({ value }) => firstIssue(messageFilterSchema, asQuery(value)),
    },
  })

  const values = useStore(form.store, (state) => state.values)
  const problem =
    useStore(form.store, (state) => state.errorMap.onChange) ??
    useStore(form.store, (state) => state.errorMap.onMount)

  const notify = useRef(onFiltersChange)
  notify.current = onFiltersChange

  // The last value that crossed the boundary in either direction, serialised: it is what stops the
  // two effects below from answering each other forever, and it makes a reset on the page land here.
  const lastSent = useRef(JSON.stringify(filters))

  useEffect(() => {
    const next = JSON.stringify(values)

    if (next === lastSent.current) {
      return
    }

    // An inverted range never leaves the toolbar: the server would answer an empty page, and the
    // screen would read "no messages" rather than "the dates are the wrong way round".
    if (firstIssue(messageFilterSchema, asQuery(values))) {
      return
    }

    lastSent.current = next
    notify.current(values)
  }, [values])

  useEffect(() => {
    const incoming = JSON.stringify(filters)

    if (incoming === lastSent.current) {
      return
    }

    lastSent.current = incoming
    form.reset(filters)
  }, [filters, form])

  const clearFilters = () => form.reset(defaultFilters)

  const hasActiveFilters =
    values.search ||
    values.status !== 'all' ||
    values.startDate ||
    values.endDate

  // Parse dates for calendar
  const startDate = values.startDate ? new Date(values.startDate) : undefined
  const endDate = values.endDate ? new Date(values.endDate) : undefined

  const handleStartDateSelect = (date: Date | undefined) => {
    form.setFieldValue('startDate', date ? format(date, 'yyyy-MM-dd') : '')
    setStartDateOpen(false)
  }

  const handleEndDateSelect = (date: Date | undefined) => {
    form.setFieldValue('endDate', date ? format(date, 'yyyy-MM-dd') : '')
    setEndDateOpen(false)
  }

  return (
    <div className="bg-muted/30 rounded-lg border">
      <div className="flex items-center gap-2 p-2">
      {/* Search */}
      <div className="relative flex-1 max-w-xs">
        <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 w-3.5 h-3.5 text-muted-foreground" />
        <form.Field name="search">
          {(field) => (
            <Input
              placeholder="Search messages..."
              value={field.state.value}
              onChange={(event) => field.handleChange(event.target.value)}
              className="h-8 pl-8 text-sm bg-background"
            />
          )}
        </form.Field>
      </div>

      {/* Status Filter */}
      <form.Field name="status">
        {(field) => (
          <Select
            value={field.state.value}
            onValueChange={(value) => field.handleChange(value as ProcessingStatus)}
          >
            <SelectTrigger className="h-8 w-[120px] text-sm">
              <SelectValue placeholder="Status" />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="all">All</SelectItem>
              <SelectItem value="processed">Processed</SelectItem>
              <SelectItem value="unprocessed">Pending</SelectItem>
              <SelectItem value="error">Error</SelectItem>
            </SelectContent>
          </Select>
        )}
      </form.Field>

      {/* Date Range with Calendar Picker */}
      <div className="flex items-center gap-1">
        {/* Start Date */}
        <Popover open={startDateOpen} onOpenChange={setStartDateOpen}>
          <PopoverTrigger asChild>
            <Button
              variant="outline"
              size="sm"
              className={cn(
                'h-8 px-2 text-xs justify-start font-normal',
                !startDate && 'text-muted-foreground',
                startDate && 'border-primary/50',
              )}
            >
              <CalendarIcon className="mr-1.5 h-3 w-3" />
              {startDate ? format(startDate, 'MMM d') : 'From'}
            </Button>
          </PopoverTrigger>
          <PopoverContent className="w-auto p-0" align="start">
            <Calendar
              mode="single"
              selected={startDate}
              onSelect={handleStartDateSelect}
              disabled={(date) => (endDate ? date > endDate : false)}
              initialFocus
            />
          </PopoverContent>
        </Popover>

        <span className="text-muted-foreground text-xs">→</span>

        {/* End Date */}
        <Popover open={endDateOpen} onOpenChange={setEndDateOpen}>
          <PopoverTrigger asChild>
            <Button
              variant="outline"
              size="sm"
              className={cn(
                'h-8 px-2 text-xs justify-start font-normal',
                !endDate && 'text-muted-foreground',
                endDate && 'border-primary/50',
              )}
            >
              <CalendarIcon className="mr-1.5 h-3 w-3" />
              {endDate ? format(endDate, 'MMM d') : 'To'}
            </Button>
          </PopoverTrigger>
          <PopoverContent className="w-auto p-0" align="start">
            <Calendar
              mode="single"
              selected={endDate}
              onSelect={handleEndDateSelect}
              disabled={(date) => (startDate ? date < startDate : false)}
              initialFocus
            />
          </PopoverContent>
        </Popover>

        {/* Clear Date Range */}
        {(startDate || endDate) && (
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="ghost"
                size="icon"
                aria-label="Clear dates"
                className="h-8 w-8"
                onClick={() => {
                  // Both fields in one change: setting them one after the other from the props this
                  // render closed over is how the start date used to survive "Clear dates".
                  form.setFieldValue('startDate', '')
                  form.setFieldValue('endDate', '')
                }}
              >
                <X className="h-3 w-3" />
              </Button>
            </TooltipTrigger>
            <TooltipContent>Clear dates</TooltipContent>
          </Tooltip>
        )}
      </div>

      {/* Clear All Filters */}
      {hasActiveFilters && (
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              variant="ghost"
              size="sm"
              onClick={clearFilters}
              className="h-8 px-2 text-xs text-muted-foreground hover:text-foreground"
            >
              <X className="w-3.5 h-3.5 mr-1" />
              Clear
            </Button>
          </TooltipTrigger>
          <TooltipContent>Clear all filters</TooltipContent>
        </Tooltip>
      )}

      {/* Spacer */}
      <div className="flex-1" />

      {/* Count */}
      <span className="text-xs text-muted-foreground tabular-nums">
        {totalCount.toLocaleString()} messages
      </span>

      {/* Auto Reprocess Failed Messages */}
      {onAutoReprocess && (
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              variant="outline"
              size="sm"
              onClick={onAutoReprocess}
              disabled={isAutoReprocessing}
              className={cn(
                'h-8 px-3 gap-1.5',
                'bg-linear-to-r from-amber-500/10 to-orange-500/10',
                'border-amber-500/30 hover:border-amber-500/50',
                'text-amber-600 dark:text-amber-400',
                'hover:from-amber-500/20 hover:to-orange-500/20',
                'transition-all duration-200',
                isAutoReprocessing && 'animate-pulse',
              )}
            >
              <Zap
                className={cn(
                  'w-3.5 h-3.5',
                  isAutoReprocessing && 'animate-spin',
                )}
              />
              <span className="text-xs font-medium">
                {isAutoReprocessing ? 'Processing...' : 'Fix Failed'}
              </span>
            </Button>
          </TooltipTrigger>
          <TooltipContent>
            Automatically reprocess all failed messages
          </TooltipContent>
        </Tooltip>
      )}

      {/* Refresh */}
      <Tooltip>
        <TooltipTrigger asChild>
          <Button
            variant="ghost"
            size="sm"
            onClick={onRefresh}
            disabled={isRefreshing}
            className="h-8 px-2"
          >
            <RefreshCw
              className={cn('w-3.5 h-3.5', isRefreshing && 'animate-spin')}
            />
          </Button>
        </TooltipTrigger>
        <TooltipContent>Refresh</TooltipContent>
      </Tooltip>
      </div>

      {/* The filter the server would refuse, said where the person can still see the control. */}
      {problem && <p className="px-2 pb-1 text-xs text-destructive">{problem}</p>}
    </div>
  )
}
