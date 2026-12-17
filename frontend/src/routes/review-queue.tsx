import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, Check, Loader2, Pencil, Plus, X } from 'lucide-react'
import { useState } from 'react'
import { toast } from 'sonner'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { Button } from '@/components/ui/button'
import { useAddAlias, useAliases, useCreateMaster, useMasters, useRenameMaster } from '@/hooks/use-curation'
import { useMatches, useReviewMatch } from '@/hooks/use-matches'
import { formatDateTime } from '@/lib/format'

/** A side as one line: the quantity, and the price when the post named one. */
function sideLine(quantity: string | null, price: string | null, preposition: string): string {
  if (!quantity) {
    return price ? `${preposition} ${price}` : 'nothing recorded'
  }

  return price ? `${quantity} ${preposition} ${price}` : quantity
}

export const Route = createFileRoute('/review-queue')({
  component: ReviewQueue,
})

function ReviewQueue() {
  return (
    <DashboardLayout>
      <div className="space-y-6">
        <div>
          <h1 className="text-2xl font-bold text-foreground">Review queue</h1>
          <p className="text-muted-foreground">
            The pairings the matcher proposed, and the spellings each medication goes by
          </p>
        </div>
        <PendingMatches />
        <CurationPanel />
      </div>
    </DashboardLayout>
  )
}

function PendingMatches() {
  const { data, isLoading, error } = useMatches({ status: 'pending', perPage: 50 })
  const review = useReviewMatch()
  const [notes, setNotes] = useState<Record<number, string>>({})

  const decide = (id: number, status: 'confirmed' | 'rejected') => {
    review.mutate(
      { id, status, notes: notes[id]?.trim() ? notes[id].trim() : undefined },
      {
        onSuccess: () => toast.success(status === 'confirmed' ? 'Match confirmed' : 'Match rejected'),
        onError: (failure) =>
          toast.error(failure instanceof Error ? failure.message : 'Could not record the review'),
      },
    )
  }

  const matches = data?.matches ?? []

  return (
    <section className="space-y-3">
      <h2 className="text-lg font-semibold text-foreground">
        Waiting for a decision
        {data && data.total > 0 && <span className="ml-2 text-sm text-teal">({data.total})</span>}
      </h2>

      <div className="glass-card overflow-hidden rounded-xl">
        {isLoading ? (
          <div className="flex h-40 items-center justify-center">
            <Loader2 className="h-8 w-8 animate-spin text-teal" />
          </div>
        ) : error ? (
          <div className="flex h-40 flex-col items-center justify-center gap-3">
            <AlertCircle className="h-10 w-10 text-destructive" />
            <p className="text-muted-foreground">
              {error instanceof Error ? error.message : 'Could not load the queue'}
            </p>
          </div>
        ) : matches.length === 0 ? (
          <div className="flex h-40 items-center justify-center px-6 text-center">
            <p className="text-muted-foreground">
              Nothing is waiting. Every pairing the matcher made has been confirmed or rejected.
            </p>
          </div>
        ) : (
          <ul className="divide-y divide-border/50">
            {matches.map((match) => (
              <li key={match.id} className="space-y-3 px-6 py-5">
                <div className="flex flex-wrap items-center justify-between gap-3">
                  <div>
                    <p className="text-sm font-medium text-foreground">
                      {match.offer?.medication_name ?? match.request?.medication_name ?? '—'}
                      <span className="ml-3 text-xs text-muted-foreground">score {match.score}</span>
                    </p>
                    <p className="text-sm text-muted-foreground">
                      Offer: {match.offer ? sideLine(match.offer.quantity ?? null, match.offer.price ?? null, 'at') : 'gone'}
                      <span className="mx-2">·</span>
                      Request:{' '}
                      {match.request ? sideLine(match.request.quantity ?? null, match.request.target_price ?? null, 'up to') : 'gone'}
                    </p>
                    <p className="text-xs text-muted-foreground">
                      Paired {formatDateTime(match.created_at)}
                    </p>
                  </div>
                  <div className="flex items-center gap-2">
                    <Button
                      size="sm"
                      onClick={() => decide(match.id, 'confirmed')}
                      disabled={review.isPending}
                    >
                      <Check className="mr-2 h-4 w-4" />
                      Confirm
                    </Button>
                    <Button
                      size="sm"
                      variant="outline"
                      onClick={() => decide(match.id, 'rejected')}
                      disabled={review.isPending}
                    >
                      <X className="mr-2 h-4 w-4" />
                      Reject
                    </Button>
                  </div>
                </div>
                <input
                  value={notes[match.id] ?? ''}
                  onChange={(event) =>
                    setNotes((current) => ({ ...current, [match.id]: event.target.value }))
                  }
                  placeholder="Note for the record (optional)"
                  className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
                />
              </li>
            ))}
          </ul>
        )}
      </div>
    </section>
  )
}

function CurationPanel() {
  const { data: masters, isLoading, error } = useMasters()
  const createMaster = useCreateMaster()
  const [name, setName] = useState('')
  const [form, setForm] = useState('')

  const submit = () => {
    if (!name.trim()) {
      return
    }

    createMaster.mutate(
      { name: name.trim(), form: form.trim() || undefined },
      {
        onSuccess: () => {
          toast.success('Medication added')
          setName('')
          setForm('')
        },
        onError: (failure) =>
          toast.error(failure instanceof Error ? failure.message : 'Could not add the medication'),
      },
    )
  }

  return (
    <section className="space-y-3">
      <h2 className="text-lg font-semibold text-foreground">Medications and their spellings</h2>
      <p className="text-sm text-muted-foreground">
        A spelling belongs to exactly one medication. When two medications genuinely share a spelling,
        give each a more specific one instead.
      </p>

      <div className="glass-card space-y-4 rounded-xl p-6">
        <div className="flex flex-wrap items-end gap-3">
          <label className="flex-1">
            <span className="mb-1 block text-sm text-muted-foreground">Medication</span>
            <input
              value={name}
              onChange={(event) => setName(event.target.value)}
              placeholder="اوجمنتين"
              className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
            />
          </label>
          <label className="w-48">
            <span className="mb-1 block text-sm text-muted-foreground">Form (optional)</span>
            <input
              value={form}
              onChange={(event) => setForm(event.target.value)}
              placeholder="اقراص"
              className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
            />
          </label>
          <Button onClick={submit} disabled={createMaster.isPending || !name.trim()}>
            {createMaster.isPending ? (
              <Loader2 className="mr-2 h-4 w-4 animate-spin" />
            ) : (
              <Plus className="mr-2 h-4 w-4" />
            )}
            Add medication
          </Button>
        </div>

        {isLoading ? (
          <div className="flex h-32 items-center justify-center">
            <Loader2 className="h-8 w-8 animate-spin text-teal" />
          </div>
        ) : error ? (
          <div className="flex h-32 flex-col items-center justify-center gap-3">
            <AlertCircle className="h-10 w-10 text-destructive" />
            <p className="text-muted-foreground">
              {error instanceof Error ? error.message : 'Could not load the medications'}
            </p>
          </div>
        ) : (masters ?? []).length === 0 ? (
          <p className="text-muted-foreground">
            No medication has been named yet. Add the first one above, then attach the spellings it
            arrives as.
          </p>
        ) : (
          <ul className="divide-y divide-border/50">
            {(masters ?? []).map((master) => (
              <MasterRow key={master.id} id={master.id} name={master.name} form={master.form ?? null} />
            ))}
          </ul>
        )}
      </div>
    </section>
  )
}

function MasterRow({ id, name, form }: { id: number; name: string; form: string | null }) {
  const { data: aliases, isLoading } = useAliases(id)
  const addAlias = useAddAlias()
  const rename = useRenameMaster()
  const [spelling, setSpelling] = useState('')
  const [editing, setEditing] = useState(false)
  const [draftName, setDraftName] = useState(name)
  const [draftForm, setDraftForm] = useState(form ?? '')

  const save = () => {
    if (!draftName.trim()) {
      return
    }

    rename.mutate(
      { id, name: draftName.trim(), form: draftForm.trim() || undefined },
      {
        onSuccess: () => {
          toast.success('Medication renamed')
          setEditing(false)
        },
        onError: (failure) =>
          toast.error(failure instanceof Error ? failure.message : 'Could not rename the medication'),
      },
    )
  }

  const submit = () => {
    if (!spelling.trim()) {
      return
    }

    addAlias.mutate(
      { alias: spelling.trim(), masterMedicationId: id },
      {
        onSuccess: () => {
          toast.success('Spelling attached')
          setSpelling('')
        },
        onError: (failure) =>
          toast.error(failure instanceof Error ? failure.message : 'Could not attach the spelling'),
      },
    )
  }

  return (
    <li className="flex flex-wrap items-center gap-3 py-4">
      {editing ? (
        <div className="flex min-w-48 flex-col gap-2">
          <input
            value={draftName}
            onChange={(event) => setDraftName(event.target.value)}
            className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground"
          />
          <input
            value={draftForm}
            onChange={(event) => setDraftForm(event.target.value)}
            placeholder="form"
            className="w-full rounded-md border border-border bg-background px-3 py-2 text-xs text-foreground placeholder:text-muted-foreground"
          />
          <div className="flex gap-2">
            <Button size="sm" onClick={save} disabled={rename.isPending || !draftName.trim()}>
              {rename.isPending ? <Loader2 className="h-4 w-4 animate-spin" /> : 'Save'}
            </Button>
            <Button size="sm" variant="outline" onClick={() => setEditing(false)}>
              Cancel
            </Button>
          </div>
        </div>
      ) : (
        <div className="flex min-w-48 items-center gap-2">
          <div>
            <p className="text-sm font-medium text-foreground">{name}</p>
            {form && <p className="text-xs text-muted-foreground">{form}</p>}
          </div>
          <Button
            size="sm"
            variant="ghost"
            aria-label={`Rename ${name}`}
            onClick={() => {
              setDraftName(name)
              setDraftForm(form ?? '')
              setEditing(true)
            }}
          >
            <Pencil className="h-4 w-4" />
          </Button>
        </div>
      )}
      <div className="flex flex-1 flex-wrap items-center gap-2">
        {isLoading ? (
          <Loader2 className="h-4 w-4 animate-spin text-teal" />
        ) : (aliases ?? []).length === 0 ? (
          <span className="text-xs text-muted-foreground">no other spelling yet</span>
        ) : (
          (aliases ?? []).map((alias) => (
            <span
              key={alias.id}
              className="rounded-full border border-border px-3 py-1 text-xs text-muted-foreground"
            >
              {alias.alias}
            </span>
          ))
        )}
      </div>
      <div className="flex items-center gap-2">
        <input
          value={spelling}
          onChange={(event) => setSpelling(event.target.value)}
          placeholder="another spelling"
          className="w-48 rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
        />
        <Button size="sm" variant="outline" onClick={submit} disabled={addAlias.isPending || !spelling.trim()}>
          {addAlias.isPending ? <Loader2 className="h-4 w-4 animate-spin" /> : <Plus className="h-4 w-4" />}
        </Button>
      </div>
    </li>
  )
}
