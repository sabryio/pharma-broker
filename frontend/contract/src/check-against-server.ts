import { Listing, Message } from './contract.js'

const base = process.env.SERVER_URL ?? 'http://127.0.0.1:8000'

async function read(path: string): Promise<unknown> {
  const response = await fetch(`${base}${path}`, { headers: { accept: 'application/json' } })

  if (!response.ok) {
    throw new Error(`${path} answered ${response.status}`)
  }

  return response.json()
}

const listings = Listing.array().parse(await read('/api/listings'))
const messages = Message.array().parse(await read('/api/messages'))

console.log(`ok: ${listings.length} listing(s), ${messages.length} message(s) match the contract`)
