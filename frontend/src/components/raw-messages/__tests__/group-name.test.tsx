// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it } from 'vitest'
import { MessageDetailPanel } from '@/components/raw-messages/message-detail-panel'
import type { RawMessage } from '@/components/raw-messages/types'

/** One message as the list hands it to the panel. */
const message = (over: Partial<RawMessage>): RawMessage =>
  ({
    id: '17',
    externalId: 'wamid-1',
    content: 'متوفر اوجمنتين',
    timestamp: '2026-12-18T11:00:00Z',
    processedAt: null,
    error: null,
    replyToId: null,
    replyToContent: null,
    replyToSender: null,
    createdAt: '2026-12-18T11:00:00Z',
    participantId: '00000000-0000-0000-0000-000000000000',
    participantName: null,
    participantJid: '201000000001@s.whatsapp.net',
    groupId: '00000000-0000-0000-0000-000000000000',
    groupName: 'صيدليات الجيزة',
    groupJid: '120363000000000001@g.us',
    offerCount: 1,
    requestCount: 0,
    status: 'processed',
    ...over,
  }) as RawMessage

/**
 * A group nobody named says so, and a group that has a name shows it.
 *
 * Red before this: a blank name fell through to the JID, so the panel printed
 * "120363000000000001@g.us" under the word Group - which reads as a name to anyone who does not
 * know what a JID is, and is what the wire's "" for an unknown name was changed to stop.
 */
describe('a group with no name', () => {
  afterEach(cleanup)

  it('says the name is unknown instead of printing the JID', () => {
    render(<MessageDetailPanel message={message({ groupName: '' })} onClose={() => {}} />)

    const label = screen.getByText('Unknown group')

    expect(label).toBeDefined()
    expect(screen.queryByText('120363000000000001@g.us')).toBeNull()
    // The JID is still reachable, on the element, rather than printed in the name's place.
    expect(label.getAttribute('title')).toBe('120363000000000001@g.us')
  })

  it('shows the name when there is one', () => {
    render(<MessageDetailPanel message={message({ groupName: 'صيدليات الجيزة' })} onClose={() => {}} />)

    expect(screen.getByText('صيدليات الجيزة')).toBeDefined()
    expect(screen.queryByText('Unknown group')).toBeNull()
  })
})
