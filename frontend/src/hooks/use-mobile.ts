import * as React from 'react'

const MOBILE_BREAKPOINT = 768
const QUERY = `(max-width: ${MOBILE_BREAKPOINT - 1}px)`

/**
 * Whether the viewport is narrow, read from the media query that defines it.
 *
 * `useSyncExternalStore` rather than state set from an effect: the viewport is an external store, so
 * subscribing to it means the first render already knows the answer. The effect version rendered the
 * desktop layout once and then corrected itself, which on a phone is a visible jump on every load.
 */
export function useIsMobile(): boolean {
  const subscribe = React.useCallback((onChange: () => void) => {
    const query = window.matchMedia(QUERY)
    query.addEventListener('change', onChange)

    return () => query.removeEventListener('change', onChange)
  }, [])

  const snapshot = React.useCallback(() => window.matchMedia(QUERY).matches, [])

  // No `window` while server-rendering, and a narrow guess would be wrong more often than a wide one.
  return React.useSyncExternalStore(subscribe, snapshot, () => false)
}
