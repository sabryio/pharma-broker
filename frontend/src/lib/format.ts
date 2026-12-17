/**
 * A timestamp as a person reads it, in the timezone the browser is in - which for a pharmacy in
 * Cairo is Cairo. The server speaks ISO 8601 in UTC on the wire; a screen never shows that, the same
 * way a till never shows a raw float.
 */
export function formatDateTime(iso: string | null | undefined): string {
  if (!iso) {
    return '—'
  }

  const at = new Date(iso)

  if (Number.isNaN(at.getTime())) {
    return '—'
  }

  return new Intl.DateTimeFormat(undefined, {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(at)
}

/**
 * A calendar day as a person reads it, in the browser's timezone. For a value that is a day rather
 * than a moment - "prioritised since this date" - a time would be an invention, and midnight UTC
 * would show up as the previous evening in Cairo.
 */
export function formatDate(iso: string | null | undefined): string {
  if (!iso) {
    return '—'
  }

  const at = new Date(iso)

  if (Number.isNaN(at.getTime())) {
    return '—'
  }

  return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium' }).format(at)
}
