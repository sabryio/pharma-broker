// @vitest-environment jsdom
import { cleanup, render, screen, waitFor } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'

const offersList = vi.fn(async () => ({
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
})
