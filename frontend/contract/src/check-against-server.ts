import { z } from 'zod'

import { MatchRow, MatchWeight, Message, Offer, Request } from './contract.js'

const base = process.env.SERVER_URL ?? 'http://127.0.0.1:8000'

async function read(path: string): Promise<unknown> {
  const response = await fetch(`${base}${path}`, { headers: { accept: 'application/json' } })

  if (!response.ok) {
    throw new Error(`${path} answered ${response.status}`)
  }

  return response.json()
}

const messages = await read('/api/messages?per_page=5')
const offers = await read('/api/offers?per_page=5')
const requests = await read('/api/requests?per_page=5')
const matches = await read('/api/matches?per_page=5')
const weights = await read('/api/weights')

const page = (name: string, body: unknown, item: z.ZodTypeAny) => {
  const parsed = z.array(item).safeParse((body as { data?: unknown }).data)

  if (!parsed.success) {
    throw new Error(`${name} rows do not match the contract: ${parsed.error.message}`)
  }

  const total = (body as { total?: unknown }).total

  if (typeof total !== 'number') {
    throw new Error(`${name} answered without a total`)
  }

  return `${parsed.data.length}/${total}`
}

console.log(
  `ok: messages ${page('messages', messages, Message)}, offers ${page('offers', offers, Offer)}, requests ${page('requests', requests, Request)}, matches ${page('matches', matches, MatchRow)}, weights ${page('weights', weights, MatchWeight)}`,
)
