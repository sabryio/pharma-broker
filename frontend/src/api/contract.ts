import { createClient } from '@contract/client'

/**
 * One client for the whole app. Every request goes through the oRPC contract, so a shape the
 * server stops answering is a type error here rather than an empty table on a page.
 *
 * The URL is relative to the app's own origin: in development Vite proxies `/api` to the Rust
 * server (vite.config.ts), and in production the two are served from the same origin. The client
 * is built on first use, not on import, so a module can be imported outside a browser.
 */
type Client = ReturnType<typeof createClient>

let client: Client | null = null

export function contract(): Client {
  if (client === null) {
    const base =
      import.meta.env.VITE_API_URL ||
      (typeof window === 'undefined' ? 'http://127.0.0.1:8000' : window.location.origin)

    client = createClient(base)
  }

  return client
}
