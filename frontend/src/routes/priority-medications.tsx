import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, Loader2, Plus, X } from 'lucide-react'
import { useState } from 'react'
import { toast } from 'sonner'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { Button } from '@/components/ui/button'
import { useMasters } from '@/hooks/use-curation'
import {
  useAddPriorityMedication,
  usePriorityMedications,
  useRemovePriorityMedication,
} from '@/hooks/use-priority-medications'
import { formatDate } from '@/lib/format'

export const Route = createFileRoute('/priority-medications')({
  component: PriorityMedications,
})

function PriorityMedications() {
  const { data: priorities, isLoading, error } = usePriorityMedications()
  const { data: masters } = useMasters()
  const add = useAddPriorityMedication()
  const remove = useRemovePriorityMedication()

  const [chosen, setChosen] = useState('')
  const [since, setSince] = useState('')

  const alreadyPrioritised = new Set((priorities ?? []).map((priority) => priority.master_medication_id))
  const available = (masters ?? []).filter((master) => !alreadyPrioritised.has(master.id))

  const submit = () => {
    if (!chosen) {
      return
    }

    add.mutate(
      { masterMedicationId: Number(chosen), activeFrom: since ? new Date(since).toISOString() : undefined },
      {
        onSuccess: () => {
          toast.success('Medication prioritised')
          setChosen('')
          setSince('')
        },
        onError: (failure) =>
          toast.error(failure instanceof Error ? failure.message : 'Could not prioritise the medication'),
      },
    )
  }

  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Priority medications</h1>
          <p className="text-muted-foreground">
            The medications this shop watches first
            {priorities && priorities.length > 0 && (
              <span className="ml-2 text-teal">({priorities.length})</span>
            )}
          </p>
        </div>

        <div className="glass-card space-y-4 rounded-xl p-6">
          <div className="flex flex-wrap items-end gap-3">
            <label className="flex-1">
              <span className="mb-1 block text-sm text-muted-foreground">Medication</span>
              <select
                value={chosen}
                onChange={(event) => setChosen(event.target.value)}
                className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground"
              >
                <option value="">Choose a medication</option>
                {available.map((master) => (
                  <option key={master.id} value={master.id}>
                    {master.name}
                    {master.form ? ` — ${master.form}` : ''}
                  </option>
                ))}
              </select>
            </label>
            <label className="w-56">
              <span className="mb-1 block text-sm text-muted-foreground">
                Priority since (optional)
              </span>
              <input
                type="date"
                value={since}
                onChange={(event) => setSince(event.target.value)}
                className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground"
              />
              {/* The browser's own date field speaks its locale (mm/dd/yyyy here); this says back
                  which day it took, so a 03/12 typed as 3 December is caught before it is saved. */}
              <span className="mt-1 block text-xs text-muted-foreground">
                {since ? `Read as ${formatDate(new Date(since).toISOString())}` : 'dd/mm/yyyy'}
              </span>
            </label>
            <Button onClick={submit} disabled={add.isPending || !chosen}>
              {add.isPending ? (
                <Loader2 className="mr-2 h-4 w-4 animate-spin" />
              ) : (
                <Plus className="mr-2 h-4 w-4" />
              )}
              Prioritise
            </Button>
          </div>
          <p className="text-sm text-muted-foreground">
            Leave the date empty when the medication was always a priority: the row then says it has
            been one from the beginning rather than pretending it started today.
          </p>
        </div>

        <div className="glass-card overflow-hidden rounded-xl">
          {isLoading ? (
            <div className="flex h-48 items-center justify-center">
              <Loader2 className="h-8 w-8 animate-spin text-teal" />
            </div>
          ) : error ? (
            <div className="flex h-48 flex-col items-center justify-center gap-3">
              <AlertCircle className="h-10 w-10 text-destructive" />
              <p className="text-muted-foreground">
                {error instanceof Error ? error.message : 'Could not load the priority medications'}
              </p>
            </div>
          ) : (priorities ?? []).length === 0 ? (
            <div className="flex h-48 items-center justify-center px-6 text-center">
              <p className="text-muted-foreground">
                No medication is prioritised yet. Pick one above and it is watched first.
              </p>
            </div>
          ) : (
            <table className="w-full">
              <thead>
                <tr className="border-b border-border">
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">
                    Medication
                  </th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">Form</th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground">
                    Priority since
                  </th>
                  <th className="px-6 py-4 text-left text-sm font-medium text-muted-foreground" />
                </tr>
              </thead>
              <tbody>
                {(priorities ?? []).map((priority) => (
                  <tr key={priority.id} className="border-b border-border/50 hover:bg-secondary/30">
                    <td className="px-6 py-4 text-sm font-medium text-foreground">{priority.name}</td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">{priority.form ?? '—'}</td>
                    <td className="px-6 py-4 text-sm text-muted-foreground">
                      {priority.active_from ? formatDate(priority.active_from) : 'from the beginning'}
                    </td>
                    <td className="px-6 py-4 text-right">
                      <Button
                        size="sm"
                        variant="ghost"
                        aria-label={`Remove ${priority.name} from the priority list`}
                        title="Remove from the priority list - the medication stays"
                        disabled={remove.isPending}
                        onClick={() =>
                          remove.mutate(priority.id, {
                            onSuccess: () =>
                              toast.success(
                                `${priority.name} is no longer prioritised - the medication itself is untouched`,
                              ),
                            onError: (failure) =>
                              toast.error(
                                failure instanceof Error ? failure.message : 'Could not remove it',
                              ),
                          })
                        }
                      >
                        <X className="h-4 w-4" />
                      </Button>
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
