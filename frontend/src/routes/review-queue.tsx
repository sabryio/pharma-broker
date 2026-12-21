import { createFileRoute } from '@tanstack/react-router'
import { AlertCircle, Check, Loader2, Pencil, Plus, X } from 'lucide-react'
import { useForm } from '@tanstack/react-form'
import { useState } from 'react'
import {
  MasterMedicationInput as masterSchema,
  MatchReviewInput as reviewSchema,
  MedicationAliasInput as aliasSchema,
  type MasterMedicationInput,
  type MatchRow,
} from '@contract/contract'
import { toast } from 'sonner'

import { rowsSentence } from '@/lib/unreadable'
import { DashboardLayout } from '@/components/layout/dashboard-layout'
import { Button } from '@/components/ui/button'
import { useAddAlias, useAliases, useCreateMaster, useMasters, useRenameMaster } from '@/hooks/use-curation'
import { useMatches, useReviewMatch } from '@/hooks/use-matches'
import { firstIssue } from '@/lib/form'
import { formatDateTime } from '@/lib/format'

function strength(concentration: string | null | undefined): string {
  return concentration ? concentration : 'no strength written'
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
            {strength(match.offer?.concentration)} against{' '}
            {strength(match.request?.concentration)}
          </p>
          <p className="text-xs text-muted-foreground">{match.reason ?? 'no reason given'} · paired {formatDateTime(match.created_at)}</p>
          {/* The question and the answer, verbatim, behind a disclosure: a reviewer who wants to know
              why these two posts are together can read what the model was shown and what it said.
              A pairing made before this record existed has neither, and says so rather than showing an
              empty box where the question should be. */}
          {match.asked || match.answer ? (
            <details className="mt-1">
              <summary className="cursor-pointer text-xs text-muted-foreground">
                What the model was shown{match.prompt_version ? ` · ${match.prompt_version}` : ''}
                {match.model ? ` · ${match.model}` : ''}
              </summary>
              <div className="mt-2 space-y-2">
                <div>
                  <p className="text-xs font-medium text-muted-foreground">Asked</p>
                  {/* `dir="ltr"` because the question is JSON: an Arabic post inside a right-to-left
                      paragraph reorders the brackets and makes the structure unreadable, which is the
                      opposite of what this block is for. */}
                  <pre dir="ltr" className="mt-1 max-h-48 overflow-auto whitespace-pre-wrap break-words rounded-md bg-secondary/40 p-2 text-xs text-foreground">
                    {match.asked ?? 'not recorded for this pairing'}
                  </pre>
                </div>
                <div>
                  <p className="text-xs font-medium text-muted-foreground">Answered</p>
                  {/* `dir="ltr"` because the question is JSON: an Arabic post inside a right-to-left
                      paragraph reorders the brackets and makes the structure unreadable, which is the
                      opposite of what this block is for. */}
                  <pre dir="ltr" className="mt-1 max-h-48 overflow-auto whitespace-pre-wrap break-words rounded-md bg-secondary/40 p-2 text-xs text-foreground">
                    {match.answer ?? 'not recorded for this pairing'}
                  </pre>
                </div>
              </div>
            </details>
          ) : (
            <p className="mt-1 text-xs text-muted-foreground">The question and answer behind this pairing were not recorded.</p>
          )}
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

/** Exported so the curation forms can be driven through the DOM in a case of their own. */
export function CurationPanel() {
  const { data: masterPage, isLoading, error } = useMasters()
  const masters = masterPage?.masters

  // A medication the server could not read is named, not dropped: a list that quietly returns nine of
  // ten is the same lie as one that returns none.
  const mastersUnreadable = rowsSentence(masterPage?.unreadable ?? [], 'medication', 'medications')
  const createMaster = useCreateMaster()

  const form = useForm({
    defaultValues: { name: '', form: '' } as MasterMedicationInput,
    validators: {
      onChange: ({ value }) => firstIssue(masterSchema, { name: value.name, form: value.form || undefined }),
    },
    onSubmit: async ({ value }) => {
      try {
        await createMaster.mutateAsync({ name: value.name.trim(), form: value.form?.trim() || undefined })
        toast.success('Medication added')
        form.reset()
      } catch (failure) {
        toast.error(failure instanceof Error ? failure.message : 'Could not add the medication')
      }
    },
  })

  return (
    <section className="space-y-3">
      <h2 className="text-lg font-semibold text-foreground">Medications and their spellings</h2>
      <p className="text-sm text-muted-foreground">
        A spelling belongs to exactly one medication. When two medications genuinely share a spelling,
        give each a more specific one instead.
      </p>

      <div className="glass-card space-y-4 rounded-xl p-6">
        <form
          className="flex flex-wrap items-start gap-3"
          onSubmit={(event) => {
            event.preventDefault()
            event.stopPropagation()
            void form.handleSubmit()
          }}
        >
        <div className="flex flex-wrap items-start gap-3">
          <form.Field name="name">
            {(field) => (
              <label className="flex-1">
                <span className="mb-1 block text-sm text-muted-foreground">Medication</span>
                <input
                  value={field.state.value}
                  onChange={(event) => field.handleChange(event.target.value)}
                  onBlur={field.handleBlur}
                  placeholder="اوجمنتين"
                  className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
                />
                {field.state.meta.isTouched && field.state.meta.errors.length > 0 && (
                  <span className="mt-1 block text-xs text-destructive">{field.state.meta.errors[0]}</span>
                )}
              </label>
            )}
          </form.Field>
          <form.Field name="form">
            {(field) => (
              <label className="w-48">
                <span className="mb-1 block text-sm text-muted-foreground">Form (optional)</span>
                <input
                  value={field.state.value ?? ''}
                  onChange={(event) => field.handleChange(event.target.value)}
                  onBlur={field.handleBlur}
                  placeholder="اقراص"
                  className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
                />
              </label>
            )}
          </form.Field>
          <form.Subscribe selector={(state) => [state.canSubmit, state.isSubmitting, state.values.name] as const}>
            {([canSubmit, isSubmitting, name]) => (
              <>
                <Button type="submit" disabled={!canSubmit || isSubmitting || createMaster.isPending || !name.trim()}>
                  {isSubmitting || createMaster.isPending ? (
                    <Loader2 className="mr-2 h-4 w-4 animate-spin" />
                  ) : (
                    <Plus className="mr-2 h-4 w-4" />
                  )}
                  Add medication
                </Button>
                {/* A disabled button with nothing saying why is a control that looks deliberate and does
                    nothing, which is the same defect as a dead one. The reason sits beside it, where the
                    person is looking, and only while it is the reason. */}
                {!name.trim() && (
                  <span className="self-center text-xs text-muted-foreground">Type a medication name to add it.</span>
                )}
              </>
            )}
          </form.Subscribe>
        </div>
        </form>

        {/* A medication the server could not read is named, not dropped: a list that quietly returns
            nine of ten is the same lie as one that returns none. */}
        {mastersUnreadable && (
          <div className="glass-card rounded-xl border-destructive/50 p-4">
            <p className="text-sm text-muted-foreground">{mastersUnreadable}</p>
          </div>
        )}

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
  const { data: aliasPage, isLoading } = useAliases(id)
  const aliases = aliasPage?.aliases
  const aliasesUnreadable = rowsSentence(aliasPage?.unreadable ?? [], 'spelling', 'spellings')
  const addAlias = useAddAlias()
  const rename = useRenameMaster()
  const [editing, setEditing] = useState(false)

  const renameForm = useForm({
    defaultValues: { name, form: form ?? '' } as MasterMedicationInput,
    validators: {
      onChange: ({ value }) => firstIssue(masterSchema, { name: value.name, form: value.form || undefined }),
    },
    onSubmit: async ({ value }) => {
      try {
        await rename.mutateAsync({ id, name: value.name.trim(), form: value.form?.trim() || undefined })
        toast.success('Medication renamed')
        setEditing(false)
      } catch (failure) {
        toast.error(failure instanceof Error ? failure.message : 'Could not rename the medication')
      }
    },
  })

  const aliasForm = useForm({
    defaultValues: { alias: '', master_medication_id: id },
    validators: { onChange: ({ value }) => firstIssue(aliasSchema, value) },
    onSubmit: async ({ value }) => {
      try {
        await addAlias.mutateAsync({ alias: value.alias.trim(), masterMedicationId: id })
        toast.success('Spelling attached')
        aliasForm.reset()
      } catch (failure) {
        toast.error(failure instanceof Error ? failure.message : 'Could not attach the spelling')
      }
    },
  })

  return (
    <li className="flex flex-wrap items-center gap-3 py-4">
      {editing ? (
        <form
          className="flex min-w-48 flex-col gap-2"
          onSubmit={(event) => {
            event.preventDefault()
            void renameForm.handleSubmit()
          }}
        >
          <renameForm.Field name="name">
            {(field) => (
              <input
                value={field.state.value}
                onChange={(event) => field.handleChange(event.target.value)}
                onBlur={field.handleBlur}
                className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground"
              />
            )}
          </renameForm.Field>
          <renameForm.Field name="form">
            {(field) => (
              <input
                value={field.state.value ?? ''}
                onChange={(event) => field.handleChange(event.target.value)}
                onBlur={field.handleBlur}
                placeholder="form"
                className="w-full rounded-md border border-border bg-background px-3 py-2 text-xs text-foreground placeholder:text-muted-foreground"
              />
            )}
          </renameForm.Field>
          <div className="flex gap-2">
            <renameForm.Subscribe selector={(state) => [state.canSubmit, state.isSubmitting] as const}>
              {([canSubmit, isSubmitting]) => (
                <Button size="sm" type="submit" disabled={!canSubmit || isSubmitting || rename.isPending}>
                  {isSubmitting || rename.isPending ? <Loader2 className="h-4 w-4 animate-spin" /> : 'Save'}
                </Button>
              )}
            </renameForm.Subscribe>
            <Button size="sm" variant="outline" onClick={() => setEditing(false)}>
              Cancel
            </Button>
          </div>
        </form>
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
              renameForm.reset({ name, form: form ?? '' })
              setEditing(true)
            }}
          >
            <Pencil className="h-4 w-4" />
          </Button>
        </div>
      )}
      {aliasesUnreadable && (
        <p className="w-full text-xs text-muted-foreground">{aliasesUnreadable}</p>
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
      <form
        className="flex items-center gap-2"
        onSubmit={(event) => {
          event.preventDefault()
          void aliasForm.handleSubmit()
        }}
      >
        <aliasForm.Field name="alias">
          {(field) => (
            <div>
              <input
                value={field.state.value}
                onChange={(event) => field.handleChange(event.target.value)}
                onBlur={field.handleBlur}
                placeholder="another spelling"
                className="w-48 rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
              />
              {field.state.meta.isTouched && field.state.meta.errors.length > 0 && (
                <p className="mt-1 text-xs text-destructive">{field.state.meta.errors[0]}</p>
              )}
            </div>
          )}
        </aliasForm.Field>
        <aliasForm.Subscribe selector={(state) => [state.canSubmit, state.isSubmitting, state.values.alias] as const}>
          {([canSubmit, isSubmitting, alias]) => (
            <Button
              size="sm"
              type="submit"
              variant="outline"
              disabled={!canSubmit || isSubmitting || addAlias.isPending || !alias.trim()}
            >
              {isSubmitting || addAlias.isPending ? (
                <Loader2 className="h-4 w-4 animate-spin" />
              ) : (
                <Plus className="h-4 w-4" />
              )}
            </Button>
          )}
        </aliasForm.Subscribe>
      </form>
    </li>
  )
}
