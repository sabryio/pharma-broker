import { readFileSync, readdirSync, statSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { describeAction, describeEvent, describeSubject } from '@/lib/audit'

describe('describeAction', () => {
  it('names the actions the server writes', () => {
    expect(describeAction('match.confirmed')).toBe('Confirmed a match')
    expect(describeAction('match.rejected')).toBe('Rejected a match')
    expect(describeAction('medication.alias_added')).toBe('Added another spelling of a medication')
  })

  // Red if an unknown action starts being swallowed: a decision the screen cannot name is still a
  // decision someone made, and showing the code is how the next person learns it needs words.
  it('shows a code it has no words for instead of hiding the decision', () => {
    expect(describeAction('match.escalated')).toBe('match.escalated')
  })
})

describe('describeSubject', () => {
  it('names the subject and keeps its id', () => {
    expect(describeSubject('match', 2)).toBe('Match #2')
    expect(describeSubject('master_medication', 41)).toBe('Medication #41')
  })

  it('falls back to the type for a subject it has no name for', () => {
    expect(describeSubject('import_batch', 9)).toBe('import_batch #9')
  })
})

describe('describeEvent', () => {
  it('says what was created, in the words the shop used', () => {
    expect(
      describeEvent({
        action: 'medication.created',
        subject_type: 'master_medication',
        subject_id: 41,
        detail: 'Augmentin 625',
      }),
    ).toBe('Added Medication #41 to the catalogue as "Augmentin 625"')
  })

  it('names both spellings of a rename', () => {
    expect(
      describeEvent({
        action: 'medication.renamed',
        subject_type: 'master_medication',
        subject_id: 41,
        detail: 'اوجمنتين → Augmentin 625',
      }),
    ).toBe('Renamed Medication #41 from "اوجمنتين" to "Augmentin 625"')
  })

  // The server writes "name (form changed)" when the name did not move, and "X → X" would read as a
  // mistake rather than as a correction to the form.
  it('does not pretend a form-only change was a rename', () => {
    expect(
      describeEvent({
        action: 'medication.renamed',
        subject_type: 'master_medication',
        subject_id: 41,
        detail: 'Augmentin 625 (form changed)',
      }),
    ).toBe('Changed the form of Medication #41, still called "Augmentin 625"')
  })

  it('shows the spelling that was added, which is what the matcher will read', () => {
    expect(
      describeEvent({
        action: 'medication.alias_added',
        subject_type: 'master_medication',
        subject_id: 41,
        detail: 'اوجمنتين',
      }),
    ).toBe('Added "اوجمنتين" as another spelling of Medication #41')
  })

  it('says when a priority starts, and says so when it starts from the beginning', () => {
    expect(
      describeEvent({
        action: 'priority.added',
        subject_type: 'master_medication',
        subject_id: 12,
        detail: 'prioritised from 2026-01-01',
      }),
    ).toBe('Started prioritising Medication #12 from 2026-01-01')

    expect(
      describeEvent({
        action: 'priority.added',
        subject_type: 'master_medication',
        subject_id: 12,
        detail: 'prioritised from the beginning',
      }),
    ).toBe('Started prioritising Medication #12, from the beginning of the record')
  })

  it('says a priority stopped without asking the reader to know what an empty detail means', () => {
    expect(
      describeEvent({
        action: 'priority.removed',
        subject_type: 'master_medication',
        subject_id: 12,
        detail: null,
      }),
    ).toBe('Stopped prioritising Medication #12')
  })

  it('carries what a deleted message said, because the row is gone', () => {
    expect(
      describeEvent({
        action: 'message.deleted',
        subject_type: 'message',
        subject_id: 812,
        detail: 'from 201011234567 (201011234567), gateway id wamid.X: "السلام عليكم"',
      }),
    ).toBe('Deleted a message from 201011234567 (201011234567), gateway id wamid.X: "السلام عليكم"')
  })

  it('reads the reclassify detail rather than printing its key and value', () => {
    expect(
      describeEvent({
        action: 'offer.reclassified',
        subject_type: 'offer',
        subject_id: 3,
        detail: 'moved to request #5, 2 pairing(s) removed',
      }),
    ).toBe('Moved Offer #3 to Request #5, dropping 2 pairings')

    expect(
      describeEvent({
        action: 'request.reclassified',
        subject_type: 'request',
        subject_id: 7,
        detail: 'moved to offer #9, 0 pairing(s) removed',
      }),
    ).toBe('Moved Request #7 to Offer #9, dropping no pairings')
  })

  it('keeps the reviewer note on a match decision', () => {
    expect(
      describeEvent({
        action: 'match.confirmed',
        subject_type: 'match',
        subject_id: 2,
        detail: 'prices agree',
      }),
    ).toBe('Confirmed Match #2 with the note "prices agree"')

    expect(
      describeEvent({ action: 'match.pending', subject_type: 'match', subject_id: 2, detail: null }),
    ).toBe('Returned to the queue Match #2')
  })

  // The fallback has to keep the decision on screen, code and all, rather than dropping it.
  it('still shows a decision it has no words for', () => {
    expect(
      describeEvent({
        action: 'import.rejected',
        subject_type: 'import_batch',
        subject_id: 9,
        detail: 'third row unreadable',
      }),
    ).toBe('import.rejected, import_batch #9: third row unreadable')
  })
})

/**
 * Every code the server records has words here.
 *
 * The list is read out of the server's own `audit::record` call sites rather than written down in
 * this file, because a list written down here is exactly the thing that goes stale: six mutations
 * landed with no words at all while the feed's own tests were green. The first two string literals
 * after each `audit::record(` are the action and the subject type.
 *
 * Red if a new mutation is recorded without words, and red if the scan stops finding the server, so
 * it cannot pass by reading nothing.
 */
function serverSources(dir: string): string[] {
  return readdirSync(dir).flatMap((entry) => {
    const path = join(dir, entry)

    if (statSync(path).isDirectory()) {
      return serverSources(path)
    }

    return path.endsWith('.rs') ? [path] : []
  })
}

function recordedCodes(): { actions: string[]; subjects: string[] } {
  const root = join(__dirname, '..', '..', '..', '..', 'server', 'src')
  const actions: string[] = []
  const subjects: string[] = []

  for (const file of serverSources(root)) {
    const source = readFileSync(file, 'utf8')

    for (const call of source.matchAll(/audit::record\(/g)) {
      const block = source.slice(call.index, call.index + 400)
      const literals = Array.from(block.matchAll(/"([^"]*)"/g), (match) => match[1])
      const [action, subject] = literals

      if (action === undefined || subject === undefined) {
        continue
      }

      if (action.endsWith('.{}')) {
        // `format!("match.{}", status)` - the statuses are the arms of the match that guards it.
        const prefix = action.slice(0, -3) // strip ".{}"
        const statuses = Array.from(source.matchAll(/"([a-z_]+)" => "/g), (match) => match[1])

        for (const status of statuses) {
          actions.push(`${prefix}.${status}`)
        }

        subjects.push(subject)
        continue
      }

      actions.push(action)
      subjects.push(subject)
    }
  }

  return { actions, subjects }
}

describe('the words cover what the server records', () => {
  it('every recorded action and subject has words', () => {
    const { actions, subjects } = recordedCodes()

    // A scan that finds no call sites is green and meaningless.
    expect(actions.length).toBeGreaterThanOrEqual(9)
    expect(subjects.length).toBeGreaterThanOrEqual(9)

    const unnamed = actions.filter((action) => describeAction(action) === action)
    expect(unnamed).toEqual([])

    const unlabelled = subjects.filter(
      (subject) => describeSubject(subject, 1) === `${subject} #1`,
    )
    expect(unlabelled).toEqual([])
  })
})
