/**
 * What a group is called when nobody knows its name.
 *
 * The wire sends the group's name as a string with "" for a name the provider cannot give, and a
 * boolean beside it. A cell that prints the name therefore prints nothing at all for those, and the
 * fallback this table used to have printed the JID - which looks like a name to anyone who does not
 * know what a JID is, and is the one thing the wire change was made to stop showing.
 */
export const UNKNOWN_GROUP = 'Unknown group'

/** The group's name, or the marker that says it is unknown. Never a blank, never a JID. */
export function groupLabel(name: string | null | undefined): string {
  const trimmed = name?.trim()

  return trimmed ? trimmed : UNKNOWN_GROUP
}
