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
