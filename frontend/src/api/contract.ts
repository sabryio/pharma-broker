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

/**
 * Every request asks for JSON and carries the session cookie, and a 401 sends the person to the
 * login page once - with the page they were on, so they land back where they were going. The login
 * page itself never triggers this: it is served by the server, not fetched through here, so there is
 * no loop to guard against.
 */
async function guardedFetch(input: RequestInfo | URL, init: RequestInit = {}): Promise<Response> {
  const headers = new Headers(init.headers)

  headers.set('accept', 'application/json')

  const response = await fetch(input, { ...init, headers, credentials: 'same-origin' })

  if (response.status === 401 && typeof window !== 'undefined') {
    const here = `${window.location.pathname}${window.location.search}`

    if (window.location.pathname !== '/login') {
      window.location.assign(`/login?next=${encodeURIComponent(here)}`)
    }
  }

  return response
}

let client: Client | null = null

export function contract(): Client {
  if (client === null) {
    const base =
      import.meta.env.VITE_API_URL ||
      (typeof window === 'undefined' ? 'http://127.0.0.1:8000' : window.location.origin)

    client = createClient(base, { fetch: guardedFetch })
  }

  return client
}
