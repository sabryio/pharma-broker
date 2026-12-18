// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from '@testing-library/react'
import { RawMessages } from '@/routes/raw-messages'
import { afterEach, describe, expect, it, vi } from 'vitest'

/**
 * The reply gate reads the session as it is now, not as it was when the list mounted.
 *
 * This is the defect that could not be photographed: with the session unlinked the handler captured
 * `configured: false` in a `useCallback` with an empty dependency list, so linking the session while
 * the list stayed mounted left Reply refusing until a reload - and a reload is exactly what a person
 * does before they report "the app is broken".
 *
 * Red if the handler goes back to an empty dependency list: the second click below would still see
 * the unlinked session and toast instead of opening the dialog.
 */

const { toastError, sessionBox } = vi.hoisted(() => ({
  toastError: vi.fn(),
  // The session the mocked hook answers with. Mutated between the two clicks: that is the whole
  // point of the test - the list stays mounted while the session changes underneath it.
  sessionBox: {
    current: { name: 'Sabry Awad', email: 'sabry@example.com', whatsclaw_configured: true, whatsclaw_status: 'connected' },
  },
}))

// Everything else in the router module stays real: the route files import from it, and a mock with
// only two exports makes those imports fail for a reason that has nothing to do with this test.
vi.mock('@tanstack/react-router', async () => {
  const actual = await vi.importActual<Record<string, unknown>>('@tanstack/react-router')
  return {
    ...actual,
    createFileRoute: () => (options: unknown) => ({ options }),
    useNavigate: () => () => {},
  }
})

vi.mock('sonner', () => ({ toast: { error: toastError, success: vi.fn() } }))

vi.mock('@/hooks/use-session', () => ({ useSession: () => ({ data: sessionBox.current }) }))

const message = {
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
  participantId: 'p-1',
  participantName: 'صيدلية الشفاء',
  participantJid: '201000000002@s.whatsapp.net',
  groupId: 'g-1',
  groupName: 'تداول الأدوية - الجيزة',
  groupJid: '120363000000000000@g.us',
  offerCount: 1,
  requestCount: 0,
  status: 'processed',
}

vi.mock('@/hooks/use-raw-messages', () => ({
  useRawMessages: () => ({
    data: { data: [message], meta: { total: 1 }, unreadable: [] },
    isLoading: false,
    isError: false,
    error: null,
    isFetching: false,
    refetch: () => {},
  }),
  useReprocessMessage: () => ({ mutate: () => {}, isPending: false }),
  useDeleteMessage: () => ({ mutate: () => {}, isPending: false }),
  useBulkReprocessMessages: () => ({ mutate: () => {}, isPending: false }),
  useBulkDeleteMessages: () => ({ mutate: () => {}, isPending: false }),
  useAutoReprocessFailed: () => ({ mutate: () => {}, isPending: false }),
}))

vi.mock('@/components/layout/dashboard-layout', () => ({
  DashboardLayout: ({ children }: { children: React.ReactNode }) => <div>{children}</div>,
}))

// The table is replaced by one button that calls the handler the route hands it: the handler is the
// subject, not the table.
vi.mock('@/components/raw-messages', async () => {
  const actual = await vi.importActual<Record<string, unknown>>('@/components/raw-messages')
  return {
    ...actual,
    FilterToolbar: () => <div />,
    PaginationBar: () => <div />,
    MessageDetailPanel: () => <div />,
    MessageActionBar: () => <div />,
    EmptyState: () => <div />,
    LoadingSkeleton: () => <div />,
    ConfirmDeleteDialog: () => <div />,
    MessageTable: ({ onReply }: { onReply: (row: typeof message) => void }) => (
      <button type="button" onClick={() => onReply(message)}>
        Reply to Sender
      </button>
    ),
  }
})

vi.mock('@/components/ui/send-message-dialog', () => ({
  SendMessageDialog: ({ open }: { open: boolean }) =>
    open ? <div data-testid="send-dialog">compose</div> : <div />,
}))

vi.mock('@/components/raw-messages/processed-items-dialog', () => ({
  ProcessedItemsDialog: () => <div />,
}))



describe('the reply gate', () => {
  afterEach(cleanup)

  it('refuses while the session is unlinked and opens the dialog once it is linked, without a reload', async () => {
    sessionBox.current = { ...sessionBox.current, whatsclaw_configured: false, whatsclaw_status: 'unconfigured' }
    toastError.mockClear()

    const { rerender } = render(<RawMessages />)

    fireEvent.click(screen.getByText('Reply to Sender'))

    expect(screen.queryByTestId('send-dialog')).toBeNull()
    expect(toastError).toHaveBeenCalledTimes(1)
    expect(String(toastError.mock.calls[0]?.[0])).toContain('no WhatsApp session is linked')

    // The session is linked while the list stays mounted: same component, same state, new session.
    sessionBox.current = { ...sessionBox.current, whatsclaw_configured: true, whatsclaw_status: 'connected' }
    rerender(<RawMessages />)

    fireEvent.click(screen.getByText('Reply to Sender'))

    expect(screen.getByTestId('send-dialog')).toBeDefined()
    expect(toastError).toHaveBeenCalledTimes(1)
  })
})
