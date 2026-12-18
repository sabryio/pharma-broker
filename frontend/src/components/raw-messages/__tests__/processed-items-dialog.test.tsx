// @vitest-environment jsdom
import { cleanup, render, screen, waitFor } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { Offer } from '@contract/contract'

/** One page of the answer the dialog reads, typed so a case can change what it returns. */
type OfferPage = {
  // `groups` is attached by the list answer beside the schema's own fields, so the page type says
  // so rather than the case reaching for `as never`.
  data: (Offer & { groups?: string[] })[]
  total: number
  per_page: number
  current_page: number
  last_page: number
  unreadable: number[]
}

const offersList = vi.fn(async (): Promise<OfferPage> => ({
  data: [
    {
      id: 17,
      message_id: 17,
      medication_name: 'لوسك كبسول',
      concentration: '20',
      status: 'active' as const,
      reading_id: null,
      confidence: 90,
      created_at: '2026-12-17T12:00:00Z',
      updated_at: '2026-12-17T12:00:00Z',
      groups: [],
    },
  ],
  total: 1,
  per_page: 100,
  current_page: 1,
  last_page: 1,
  unreadable: [],
}))

const requestsList = vi.fn(async () => ({
  data: [],
  total: 0,
  per_page: 100,
  current_page: 1,
  last_page: 1,
  unreadable: [],
}))

vi.mock('@/api/contract', () => ({
  contract: () => ({ offers: { list: offersList }, requests: { list: requestsList } }),
}))

const { ProcessedItemsDialog } = await import('@/components/raw-messages/processed-items-dialog')

/**
 * The dialog asks for one message's posts, by that message's id, and shows what came back.
 *
 * Red if it goes back to fetching `/api/raw-messages/{id}/items` - a route the server has never
 * served - or if it asks for every post in the shop: the panel would then show another message's
 * medication under this message's heading, which is worse than an error because it looks right.
 */
/** One offer row as the list answers it, with nothing stated unless the case says so. */
const post = (over: Partial<Offer> = {}): Offer & { groups: string[] } => ({
  id: 17,
  message_id: 17,
  medication_name: 'لوسك كبسول',
  concentration: '20',
  status: 'active',
  reading_id: 3,
  confidence: 90,
  created_at: '2026-12-17T12:00:00Z',
  updated_at: '2026-12-17T12:00:00Z',
  groups: [],
  quantity: null,
  unit: null,
  price: null,
  expiry: null,
  quantity_text: null,
  unit_text: null,
  price_text: null,
  expiry_text: null,
  ...over,
})

describe('the processed items dialog', () => {
  afterEach(cleanup)

  it('asks for this message and shows what the server answered', async () => {
    render(
      <ProcessedItemsDialog
        message={
          {
            id: '17',
            externalId: 'wamid-1',
            content: 'متوفر لوسك كبسول 20',
            timestamp: '2026-12-17T12:00:00Z',
            processedAt: null,
            error: null,
            replyToId: null,
            replyToContent: null,
            replyToSender: null,
            createdAt: '2026-12-17T12:00:00Z',
            participantId: '00000000-0000-0000-0000-000000000000',
            participantName: null,
            participantJid: null,
            groupId: '00000000-0000-0000-0000-000000000000',
            groupName: null,
            groupJid: null,
            offerCount: 1,
            requestCount: 0,
            status: 'processed',
          } as never
        }
        onClose={() => {}}
      />,
    )

    await waitFor(() => expect(screen.getByText('لوسك كبسول')).toBeDefined())

    expect(offersList).toHaveBeenCalledWith({ message_id: 17, per_page: 100 })
    expect(requestsList).toHaveBeenCalledWith({ message_id: 17, per_page: 100 })
    expect(screen.getByText('Offers (1)')).toBeDefined()
  })

  /**
   * What the post stated is on the card, and what it did not state is not.
   *
   * Red if the card prints a value the server did not send (it would have to be invented here), if
   * a value the shop never stated turns into a chip or a zero, or if the words a value was taken
   * from are dropped - a chip a reviewer cannot trace back to the sentence is a number to be
   * trusted rather than checked.
   */
  it('shows what the post stated, and nothing it did not', async () => {
    offersList.mockImplementationOnce(async () => ({
      data: [
        post({
          id: 18,
          quantity: '12',
          unit: 'علبة',
          price: '95',
          expiry: '2028',
          quantity_text: '12 علبه',
          unit_text: 'علبه',
          price_text: 'سعر 95',
          expiry_text: 'ت 28',
        }),
        post({ id: 19, medication_name: 'كونجستال' }),
      ],
      total: 2,
      per_page: 100,
      current_page: 1,
      last_page: 1,
      unreadable: [],
    }))

    render(
      <ProcessedItemsDialog
        message={
          {
            id: '17',
            externalId: 'wamid-1',
            content: 'متوفر لوسك كبسول 12 علبه سعر 95 ت 28',
            timestamp: '2026-12-17T12:00:00Z',
            processedAt: null,
            error: null,
            replyToId: null,
            replyToContent: null,
            replyToSender: null,
            createdAt: '2026-12-17T12:00:00Z',
            participantId: '00000000-0000-0000-0000-000000000000',
            participantName: null,
            participantJid: null,
            groupId: '00000000-0000-0000-0000-000000000000',
            groupName: null,
            groupJid: null,
            offerCount: 2,
            requestCount: 0,
            status: 'processed',
          } as never
        }
        onClose={() => {}}
      />,
    )

    await waitFor(() => expect(screen.getByText('لوسك كبسول')).toBeDefined())

    // The three the first post stated, each carrying the words it came from.
    expect(screen.getByText('12 علبة').getAttribute('title')).toBe('12 علبه')
    expect(screen.getByText('95').getAttribute('title')).toBe('سعر 95')
    expect(screen.getByText('2028').getAttribute('title')).toBe('ت 28')

    // The second post stated none of them, so its card has no terms at all: one group on the page,
    // not two. This is the assertion a zero would fail, and the one a "95 appears once" check does
    // not - a card that printed `0` for the missing price would still pass that.
    expect(screen.getAllByRole('group', { name: 'ما ذكره المنشور' })).toHaveLength(1)
    expect(screen.getByText('كونجستال')).toBeDefined()
  })
})
