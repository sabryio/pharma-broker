import { z } from 'zod'

import { MatchRow, Message, Offer, PriorityMedication, Request } from './contract.js'

/**
 * Proves the running server still matches the contract.
 *
 * The `/api` routes answer 401 without a session, so this signs in first through the server's own
 * login form - the CSRF token and the session cookie are read from `/login`, not faked - and carries
 * the cookie on every read. Credentials come from `CHECK_EMAIL` and `CHECK_PASSWORD`; nothing is
 * stored in the tree, and a missing pair fails loudly instead of reading as a pass.
 */
const base = process.env.SERVER_URL ?? 'http://127.0.0.1:8000'
const email = process.env.CHECK_EMAIL
const password = process.env.CHECK_PASSWORD

if (!email || !password) {
  throw new Error(
    'CHECK_EMAIL and CHECK_PASSWORD are required: the /api routes answer 401 without a session, and a ' +
      'schema check that cannot sign in is a check that never ran.',
  )
}

const credentials: { email: string; password: string } = { email, password }
const jar = new Map<string, string>()

function keepCookies(response: Response): void {
  for (const cookie of response.headers.getSetCookie()) {
    const [pair] = cookie.split(';')
    const index = pair?.indexOf('=') ?? -1

    if (pair && index > 0) {
      jar.set(pair.slice(0, index).trim(), pair.slice(index + 1).trim())
    }
  }
}

function cookieHeader(): string {
  return [...jar.entries()].map(([name, value]) => `${name}=${value}`).join('; ')
}

async function signIn(): Promise<void> {
  const form = await fetch(`${base}/login`, { headers: { accept: 'text/html' } })
  keepCookies(form)

  if (!form.ok) {
    throw new Error(`/login answered ${form.status}`)
  }

  const html = await form.text()
  const token = /name="_token"[^>]*value="([^"]+)"/.exec(html)?.[1] ?? ''

  const posted = await fetch(`${base}/login`, {
    method: 'POST',
    redirect: 'manual',
    headers: {
      'content-type': 'application/x-www-form-urlencoded',
      cookie: cookieHeader(),
      accept: 'text/html',
    },
    body: new URLSearchParams({ _token: token, ...credentials }).toString(),
  })
  keepCookies(posted)

  if (posted.status !== 302 && posted.status !== 303) {
    throw new Error(`/login answered ${posted.status} for the check's own account - the credentials are wrong`)
  }
}

async function read(path: string): Promise<unknown> {
  const response = await fetch(`${base}${path}`, {
    headers: { accept: 'application/json', cookie: cookieHeader() },
  })

  if (!response.ok) {
    throw new Error(`${path} answered ${response.status}`)
  }

  return response.json()
}

const page = (name: string, body: unknown, item: z.ZodTypeAny, extra: z.ZodObject<z.ZodRawShape> = z.object({})) => {
  const parsed = z.array(item).safeParse((body as { data?: unknown }).data)

  if (!parsed.success) {
    throw new Error(`${name} rows do not match the contract: ${parsed.error.message}`)
  }

  const envelope = extra.extend({ total: z.number().int() }).safeParse(body)

  if (!envelope.success) {
    throw new Error(`${name} answered without what the contract names: ${envelope.error.message}`)
  }

  return `${parsed.data.length}/${envelope.data.total}`
}

await signIn()

const messages = await read('/api/messages?per_page=5')
const offers = await read('/api/offers?per_page=5')
const requests = await read('/api/requests?per_page=5')
const matches = await read('/api/matches?per_page=5')
const priorities = await read('/api/priority-medications')

const unreadable = z.object({ unreadable: z.array(z.number().int()) })

console.log(
  [
    `messages ${page('messages', messages, Message)}`,
    `offers ${page('offers', offers, Offer, unreadable)}`,
    `requests ${page('requests', requests, Request, unreadable)}`,
    `matches ${page(
      'matches',
      matches,
      MatchRow,
      unreadable.extend({
        sides_unreadable: z.object({ offers: z.array(z.number().int()), requests: z.array(z.number().int()) }),
      }),
    )}`,
    `priority medications ${page(
      'priority medications',
      priorities,
      PriorityMedication,
      z.object({
        unreadable: z.array(z.number().int()),
        medications_unreadable: z.array(z.number().int()),
      }),
    )}`,
  ].join('\n'),
)
