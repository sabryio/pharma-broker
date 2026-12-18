// @vitest-environment jsdom
import { describe, expect, it } from 'vitest'

import { loadPersistedState } from '@/store/middleware/persistence'

/**
 * The UI state the app restores carries the sidebar and nothing else.
 *
 * Red if hydration starts restoring a `theme` again: the app has one theme, nothing consumes a
 * theme preference, and a key that is persisted and never honoured is a setting that lies about
 * being one. The stale key is written here on purpose, because that is what an older build left in
 * somebody's browser.
 */
describe('the persisted UI state', () => {
  it('ignores a theme written by an older build', () => {
    localStorage.setItem(
      'pharma-ui-state',
      JSON.stringify({ sidebarCollapsed: true, theme: 'light' }),
    )

    const ui = loadPersistedState().ui as Record<string, unknown>

    expect(ui.sidebarCollapsed).toBe(true)
    expect('theme' in ui).toBe(false)
  })
})
