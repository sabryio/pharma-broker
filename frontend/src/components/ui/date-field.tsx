import { useEffect, useId, useRef, useState } from 'react'

import { formatDate } from '@/lib/format'

/**
 * A day typed by a person, read the way the shop writes days: dd/mm/yyyy.
 *
 * The native `<input type="date">` cannot carry this. Its format hint follows the browser's UI
 * language rather than the page's locale - proved with a CDP locale override and with Chrome's
 * --lang, in both of which the field still printed mm/dd/yyyy - so 03/12 typed meaning 3 December
 * silently became 12 March. This field is a text input with our own parsing: fixed dd/mm/yyyy, the
 * day echoed back in words before the value is submitted, and a refusal that names the shape instead
 * of guessing.
 */

/** The three separators a shop actually types. */
const SEPARATORS = /[-./]/

/** A day as the field holds it: an ISO calendar day (yyyy-mm-dd), or nothing. */
export type DayValue = string | null

export type ParseResult =
  | { ok: true; value: string }
  | { ok: false; reason: 'shape' | 'impossible' }

/**
 * Read "3/12/2026", "03-12-2026" or "03.12.2026" as 3 December 2026.
 *
 * Red if the order ever becomes guessable: a first part above 31 with a second part above 12 would
 * still be refused rather than read as mm/dd, because a field that guesses is worse than one that
 * asks. A two-digit year is refused too - "3/12/26" is a typo, not 2026.
 */
export function parseDay(text: string): ParseResult {
  const trimmed = text.trim()

  const parts = trimmed.split(SEPARATORS)

  if (parts.length !== 3) {
    return { ok: false, reason: 'shape' }
  }

  const [dayPart = '', monthPart = '', yearPart = ''] = parts

  if (!/^\d{1,2}$/.test(dayPart) || !/^\d{1,2}$/.test(monthPart) || !/^\d{4}$/.test(yearPart)) {
    return { ok: false, reason: 'shape' }
  }

  const day = Number(dayPart)
  const month = Number(monthPart)
  const year = Number(yearPart)

  if (month < 1 || month > 12 || day < 1) {
    return { ok: false, reason: 'impossible' }
  }

  // The calendar decides: 31/02 is refused because February has no 31st, not because a table says so.
  const candidate = new Date(Date.UTC(year, month - 1, day))

  if (
    candidate.getUTCFullYear() !== year ||
    candidate.getUTCMonth() !== month - 1 ||
    candidate.getUTCDate() !== day
  ) {
    return { ok: false, reason: 'impossible' }
  }

  const iso = `${String(year).padStart(4, '0')}-${String(month).padStart(2, '0')}-${String(day).padStart(2, '0')}`

  return { ok: true, value: iso }
}

/** The words the field says, in the two languages this shop reads. */
const STRINGS = {
  en: {
    label: 'Day',
    hint: 'dd/mm/yyyy',
    echo: (day: string) => `Read as ${day}`,
    shape: 'Type a day as dd/mm/yyyy, for example 03/12/2026.',
    impossible: 'That day does not exist in the calendar. Check the month and the day.',
  },
  ar: {
    label: 'اليوم',
    hint: 'يوم/شهر/سنة',
    echo: (day: string) => `قُرئ كـ ${day}`,
    shape: 'اكتب اليوم بالشكل يوم/شهر/سنة، مثال ٠٣/١٢/٢٠٢٦.',
    impossible: 'هذا اليوم غير موجود في التقويم. راجع الشهر واليوم.',
  },
} as const

function strings() {
  const language = typeof navigator === 'undefined' ? 'en' : navigator.language

  return language.toLowerCase().startsWith('ar') ? STRINGS.ar : STRINGS.en
}

export interface DateFieldProps {
  /** The day as ISO (yyyy-mm-dd), or null. */
  value: DayValue
  /** Called with the ISO day, or null when the field is emptied. Never called with a guess. */
  onChange: (value: DayValue) => void
  label: string
  disabled?: boolean
  /** Said under the field while it is empty and nothing is wrong yet. */
  hint?: string
  /**
   * What the form's validator objects to, when it does. It wins over the field's own reading: the
   * contract's schema decides, and the parsing here only decides whether it can read the day at all.
   */
  error?: string | null
  /** Called when the field loses focus, so the form can mark it touched. */
  onBlur?: () => void
}

export function DateField({ value, onChange, label, disabled = false, hint, error, onBlur }: DateFieldProps) {
  const id = useId()
  const [text, setText] = useState(() => (value ? toTyped(value) : ''))
  const [ownError, setOwnError] = useState<string | null>(null)
  const shown = error ?? ownError
  const words = strings()

  // Follow the value when the form changes it from outside - a reset after a save, say. The ref is
  // what keeps this from fighting the typing: a half-typed day also reports null, and clearing the
  // text on every null would make the field impossible to fill.
  const lastValue = useRef(value)

  useEffect(() => {
    if (value === lastValue.current) {
      return
    }

    lastValue.current = value
    setText(value ? toTyped(value) : '')
    setOwnError(null)
  }, [value])

  const commit = (next: string) => {
    setText(next)

    if (next.trim() === '') {
      setOwnError(null)
      onChange(null)

      return
    }

    const parsed = parseDay(next)

    if (parsed.ok) {
      setOwnError(null)
      onChange(parsed.value)

      return
    }

    // A half-typed day is not an error yet: only a complete, unreadable one is.
    setOwnError(next.trim().length >= 8 ? (parsed.reason === 'impossible' ? words.impossible : words.shape) : null)
    onChange(null)
  }

  return (
    <div>
      <label htmlFor={id} className="mb-1 block text-sm text-muted-foreground">
        {label}
      </label>
      <input
        id={id}
        type="text"
        inputMode="numeric"
        autoComplete="off"
        disabled={disabled}
        value={text}
        placeholder={words.hint}
        aria-invalid={shown !== null}
        aria-describedby={`${id}-note`}
        onChange={(event) => commit(event.target.value)}
        onBlur={onBlur}
        className="w-full rounded-md border border-border bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground"
      />
      <p
        id={`${id}-note`}
        className={shown ? 'mt-1 block text-xs text-destructive' : 'mt-1 block text-xs text-muted-foreground'}
      >
        {shown ?? (value ? words.echo(formatDate(value)) : (hint ?? words.hint))}
      </p>
    </div>
  )
}

/** The ISO day as it is typed back in: dd/mm/yyyy. */
function toTyped(iso: string): string {
  const [year, month, day] = iso.split('-')

  return `${day}/${month}/${year}`
}
