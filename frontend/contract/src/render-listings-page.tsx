import { renderToStaticMarkup } from 'react-dom/server'

import { ListingsPage } from './pages/ListingsPage.js'
import type { ContractRouterClient } from '@orpc/contract'
import type { contract } from './contract.js'

const listings = [
      {
        id: 1,
        message_id: 1,
        kind: 'offer' as const,
        medication_name: 'اوجمنتين',
        quantity: '20 علبه',
        price: '95',
        confidence: 85,
        created_at: '2026-12-17T11:28:07Z',
        updated_at: '2026-12-17T11:28:07Z',
      },
      {
        id: 2,
        message_id: 2,
        kind: 'request' as const,
        medication_name: 'كونجستال',
        quantity: '20 قرص',
        price: null,
        confidence: 75,
        created_at: '2026-12-17T11:29:00Z',
        updated_at: '2026-12-17T11:29:00Z',
      },
]

const client = {
  listings: {
    list: async () => listings,
  },
} as unknown as ContractRouterClient<typeof contract>

process.stdout.write(renderToStaticMarkup(<ListingsPage client={client} initialListings={listings} />) + '\n')
