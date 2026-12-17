import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'

/**
 * No screen prints a server code where a word belongs.
 *
 * The scan reads the app's own source: an expression whose whole content is `something.status`,
 * `something.kind` or `something.source` sitting where a child element goes is a code word on its way
 * to a pharmacist. The same expression as a prop value (`value={filters.status}`) is a value being
 * passed, not a word being shown, so it is not a finding.
 *
 * Red if any of the seven sites that used to do this comes back - and the guard at the end fails if
 * the scan stops finding files, so it cannot pass by reading nothing.
 */
const RAW = /\{([\w.?[\]]+)\.(status|kind|source)\}/g

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((entry) => {
    const path = join(dir, entry)

    if (statSync(path).isDirectory()) {
      return entry === '__tests__' ? [] : sources(path)
    }

    return path.endsWith('.tsx') ? [path] : []
  })
}

describe('raw server codes on screen', () => {
  it('no component renders one where a label belongs', () => {
    const files = sources(join(__dirname, '..', '..'))
    const offences: string[] = []

    for (const file of files) {
      const lines = readFileSync(file, 'utf8').split('\n')

      lines.forEach((line, index) => {
        for (const match of line.matchAll(RAW)) {
          const before = line.slice(0, match.index).trimEnd()
          const isValue = before.endsWith('=') || before.endsWith(':') || before.endsWith('(') || before.endsWith(',')

          if (!isValue) {
            offences.push(`${file.replace(join(__dirname, '..', '..'), 'src')}:${index + 1} shows ${match[0]}`)
          }
        }
      })
    }

    // A scan that reads no files is green and meaningless.
    expect(files.length).toBeGreaterThan(40)
    expect(offences).toEqual([])
  })
})
