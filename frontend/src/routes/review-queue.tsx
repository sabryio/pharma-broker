import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, Check, Loader2, Pencil, Plus, X } from 'lucide-react'
import { useForm } from '@tanstack/react-form'
import { useState } from 'react'
import { MatchReviewInput as reviewSchema, type MatchRow } from '@contract/contract'
import { toast } from 'sonner'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { Button } from '@/components/ui/button'
import { useAddAlias, useAliases, useCreateMaster, useMasters, useRenameMaster } from '@/hooks/use-curation'
import { useMatches, useReviewMatch } from '@/hooks/use-matches'
import { firstIssue } from '@/lib/form'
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

  const matches = data?.matches ?? []

  return (
    <section className="space-y-3">
      <h2 className="text-lg font-semibold text-foreground">Awaiting review</h2>
      {isLoading ? (
        <p className="text-sm text-muted-foreground">Loading the queue</p>
      ) : error ? (
        <p className="text-sm text-destructive">
          {error instanceof Error ? error.message : 'Could not read the queue'}
        </p>
      ) : matches.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          Nothing is waiting. Run the matcher from the matches page to pair the offers and requests.
        </p>
      ) : (
        <ul className="space-y-3">
          {matches.map((match) => (
            <MatchReview key={match.id} match={match} />
          ))}
        </ul>
      )}
    </section>
  )
}

/**
 * One pairing and its decision.
 *
 * The note is a form field and the decision is the button pressed, so the form holds both: pressing
 * Confirm or Reject sets the status and submits, which means the note and the decision travel
 * together and the reviewer never has to remember to save one before the other.
 */
function MatchReview({ match }: { match: MatchRow }) {
  const review = useReviewMatch()

  const form = useForm({
    defaultValues: { status: 'pending' as 'pending' | 'confirmed' | 'rejected', notes: '' },
    validators: {
      onChange: ({ value }) => firstIssue(reviewSchema, value),
    },
    onSubmit: async ({ value }) => {
      try {
        await review.mutateAsync({
          id: match.id,
          status: value.status,
          notes: value.notes.trim() ? value.notes.trim() : undefined,
        })
        toast.success(value.status === 'confirmed' ? 'Match confirmed' : 'Match rejected')
      } catch (failure) {
        toast.error(failure instanceof Error ? failure.message : 'Could not record the review')
      }
    },
  })

  const decide = (status: 'confirmed' | 'rejected') => {
    form.setFieldValue('status', status)
    void form.handleSubmit()
  }

  return (
    <li className="glass-card space-y-3 rounded-xl p-4">
      <div className="flex items-start justify-between gap-4">
        <div className="space-y-1">
          <p className="text-sm font-medium text-foreground">
            {match.offer?.medication_name ?? 'The offer is gone'}
          </p>
          <p className="text-sm text-muted-foreground">
            {sideLine(match.offer?.quantity ?? null, match.offer?.price ?? null, 'at')} against{' '}
            {sideLine(match.request?.quantity ?? null, match.request?.target_price ?? null, 'up to')}
          </p>
          <p className="text-xs text-muted-foreground">Score {match.score} · paired {formatDateTime(match.created_at)}</p>
        </div>
        <div className="flex items-center gap-2">
          <Button size="sm" onClick={() => decide('confirmed')} disabled={review.isPending}>
            <Check className="mr-2 h-4 w-4" />
            Confirm
          </Button>
          <Button size="sm" variant="outline" onClick={() => decide('rejected')} disabled={review.isPending}>
            <X className="mr-2 h-4 w-4" />
            Reject
          </Button>
        </div>
      </div>

      <form.Field name="notes">
        {(field) => (
          <div>
            <input
              value={field.state.value}
              onChange={(event) => field.handleChange(event.target.value)}
              onBlur={field.handleBlur}
              placeholder="Note for the record (optional)"
              className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
            />
            {field.state.meta.errors.length > 0 && (
              <p className="mt-1 text-xs text-destructive">{field.state.meta.errors[0]}</p>
            )}
          </div>
        )}
      </form.Field>
    </li>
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
