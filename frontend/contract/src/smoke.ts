import { createClient } from './client.js'

const client = createClient(process.env.SERVER_URL ?? 'http://127.0.0.1:8000')

const offers = await client.offers.list({ per_page: 5 })
const requests = await client.requests.list({ per_page: 5 })

for (const offer of offers.data) {
  console.log(`offer\t${offer.medication_name}\t${offer.quantity ?? '-'}\t${offer.price ?? '-'}\t${offer.confidence}%`)
}

for (const request of requests.data) {
  console.log(`request\t${request.medication_name}\t${request.quantity ?? '-'}\t${request.target_price ?? '-'}\t${request.confidence}%`)
}

console.log(
  `client ok: ${offers.total} offer(s), ${requests.total} request(s) through the oRPC contract`,
)
