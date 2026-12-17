import { useEffect, useState } from 'react'

import type { ContractRouterClient } from '@orpc/contract'

import type { Listing, contract } from '../contract.js'

type Client = ContractRouterClient<typeof contract>

const LABELS = {
  title: 'العروض والطلبات',
  offer: 'متوفر',
  request: 'مطلوب',
  quantity: 'الكمية',
  price: 'السعر',
  confidence: 'الثقة',
  empty: 'لا توجد عروض أو طلبات بعد.',
  loading: 'جارٍ التحميل…',
  failed: 'تعذر تحميل العروض والطلبات.',
} as const

export function ListingsPage({
  client,
  initialListings = null,
}: {
  client: Client
  /** The first page, when the server already has it, so the page is not empty on first paint. */
  initialListings?: Listing[] | null
}) {
  const [listings, setListings] = useState<Listing[] | null>(initialListings)
  const [failed, setFailed] = useState(false)

  useEffect(() => {
    let active = true

    client.listings
      .list()
      .then((rows) => {
        if (active) {
          setListings(rows)
        }
      })
      .catch(() => {
        if (active) {
          setFailed(true)
        }
      })

    return () => {
      active = false
    }
  }, [client])

  return (
    <main dir="rtl" lang="ar" className="mx-auto min-h-screen max-w-3xl bg-white p-6 leading-relaxed text-gray-900 dark:bg-gray-950 dark:text-gray-100">
      <h1 className="text-2xl font-semibold tracking-tight">{LABELS.title}</h1>

      {failed && <p className="mt-4 text-red-700">{LABELS.failed}</p>}
      {!failed && listings === null && <p className="mt-4 text-gray-600 dark:text-gray-300">{LABELS.loading}</p>}
      {listings?.length === 0 && <p className="mt-4 text-gray-600 dark:text-gray-300">{LABELS.empty}</p>}

      {listings && listings.length > 0 && (
        <ul className="mt-6 flex flex-col gap-3">
          {listings.map((listing) => (
            <li key={listing.id} className="flex flex-wrap items-baseline gap-x-3 gap-y-1 rounded-lg border border-gray-200 bg-gray-50 px-4 py-3 dark:border-gray-800 dark:bg-gray-900">
              <span
                className={
                  listing.kind === 'offer'
                    ? 'rounded bg-green-100 px-2 py-0.5 text-sm font-medium text-green-900 dark:bg-green-900/40 dark:text-green-100'
                    : 'rounded bg-amber-100 px-2 py-0.5 text-sm font-medium text-amber-900 dark:bg-amber-900/40 dark:text-amber-100'
                }
              >
                {LABELS[listing.kind]}
              </span>
              <span className="text-lg font-semibold">{listing.medication_name}</span>
              {listing.quantity && (
                <span className="text-sm text-gray-600 dark:text-gray-300">
                  {LABELS.quantity}: {listing.quantity}
                </span>
              )}
              {listing.price && (
                <span className="text-sm text-gray-600 dark:text-gray-300">
                  {LABELS.price}: {listing.price}
                </span>
              )}
              <span className="text-xs text-gray-500 dark:text-gray-400">
                {LABELS.confidence}: {listing.confidence}%
              </span>
            </li>
          ))}
        </ul>
      )}
    </main>
  )
}
