/**
 * The zone the shop counts its days in.
 *
 * The dashboard's chart buckets offers and requests by calendar day, and a day computed in UTC puts a
 * Cairo evening's posts on the next row. The server buckets in whatever zone it is handed and says so
 * in its own comment; this is the half that hands it one. A browser that will not say gets `UTC`,
 * which is what the server falls back to as well, so the two agree rather than disagreeing silently.
 */
export function shopZone(): string {
  try {
    const zone = Intl.DateTimeFormat().resolvedOptions().timeZone

    return zone && zone.trim() ? zone.trim() : 'UTC'
  } catch {
    return 'UTC'
  }
}
