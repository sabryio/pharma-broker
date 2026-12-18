/**
 * What a list says when the server could not read some of its rows.
 *
 * The sentence names which row and which kind, not only how many. "1 row could not be read" is true
 * and useless on a screen where an id could belong to a pairing, to the offer it names, or to the
 * medication a priority names. A null answer means there is nothing to say, so the screen shows no
 * banner rather than a banner about nothing.
 */

function ids(values: number[]): string {
  return values.join(', ')
}

function plural(count: number, one: string, many: string): string {
  return count === 1 ? one : many
}

/**
 * The matches screen: the pairings that could not be read, and the sides a shown pairing is missing.
 *
 * A pairing whose offer cannot be read is still shown, so it is not in `unreadable`: it is named
 * under the side it lost, which is the difference between "the offer is gone" and "this version
 * cannot read the offer".
 */
export function pairingSentence(
  unreadable: number[],
  sides: { offers: number[]; requests: number[] },
): string | null {
  const parts: string[] = []

  if (unreadable.length > 0) {
    parts.push(
      `${unreadable.length} ${plural(unreadable.length, 'pairing', 'pairings')} could not be read and ` +
        `${plural(unreadable.length, 'is', 'are')} not shown here, though ` +
        `${plural(unreadable.length, 'it is', 'they are')} still in the shop's data. ` +
        `${plural(unreadable.length, 'Its id is', 'Their ids are')} ${ids(unreadable)}.`,
    )
  }

  for (const [kind, missing] of [
    ['offer', sides.offers],
    ['request', sides.requests],
  ] as const) {
    if (missing.length === 0) {
      continue
    }

    parts.push(
      `${missing.length} ${kind}${plural(missing.length, '', 's')} could not be read, so ` +
        `${plural(missing.length, 'the pairing that names it is', 'the pairings that name them are')} ` +
        `shown with the ${kind} absent and its id in place of it. ` +
        `${plural(missing.length, 'Its id is', 'Their ids are')} ${ids(missing)}.`,
    )
  }

  return parts.length > 0 ? parts.join(' ') : null
}

/**
 * The priority medications screen: the priorities that could not be read, and the medications a shown
 * priority names but this version cannot read.
 */
export function prioritySentence(unreadable: number[], medications: number[]): string | null {
  const parts: string[] = []

  if (unreadable.length > 0) {
    parts.push(
      `${unreadable.length} ${plural(unreadable.length, 'row', 'rows')} could not be read and ` +
        `${plural(unreadable.length, 'is', 'are')} not shown, though ` +
        `${plural(unreadable.length, 'it is', 'they are')} still in the shop's data. ` +
        `${plural(unreadable.length, 'Its id is', 'Their ids are')} ${ids(unreadable)}.`,
    )
  }

  if (medications.length > 0) {
    parts.push(
      `${medications.length} ${plural(medications.length, 'medication', 'medications')} could not be read, ` +
        `so ${plural(medications.length, 'the priority that names it shows', 'the priorities that name them show')} ` +
        `the medication's id instead of its name. ` +
        `${plural(medications.length, 'Its id is', 'Their ids are')} ${ids(medications)}.`,
    )
  }

  return parts.length > 0 ? parts.join(' ') : null
}

/**
 * A list whose rows are all one kind: the ids, and the fact that they are still there.
 *
 * `one` and `many` are the caller's words for its own rows, because "1 row" says nothing on a screen
 * where the reader has to go and find it.
 */
export function rowsSentence(unreadable: number[], one: string, many: string): string | null {
  if (unreadable.length === 0) {
    return null
  }

  return (
    `${unreadable.length} ${plural(unreadable.length, one, many)} could not be read and ` +
    `${plural(unreadable.length, 'is', 'are')} not shown, though ` +
    `${plural(unreadable.length, 'it is', 'they are')} still in the shop's data. ` +
    `${plural(unreadable.length, 'Its id is', 'Their ids are')} ${ids(unreadable)}.`
  )
}
