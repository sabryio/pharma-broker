import { createClient } from './client.js'

const client = createClient(process.env.SERVER_URL ?? 'http://127.0.0.1:8000')
const listings = await client.listings.list()

for (const listing of listings) {
  console.log(`${listing.kind}\t${listing.medication_name}\t${listing.quantity ?? '-'}\t${listing.price ?? '-'}\t${listing.confidence}%`)
}

console.log(`client ok: ${listings.length} listing(s) through the oRPC contract`)
