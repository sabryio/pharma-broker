import { createClient } from '@contract/client'

/**
 * One client for the whole app. Every request goes through the oRPC contract, so a shape the
 * server stops answering is a type error here rather than an empty table on a page.
 *
 * The URL is relative to the app's own origin: in development Vite proxies `/api` to the Rust
 * server (vite.config.ts), and in production the two are served from the same origin.
 */
export const contractClient = createClient(
  import.meta.env.VITE_API_URL || window.location.origin,
)
