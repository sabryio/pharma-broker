// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'

const mutateAsync = vi.fn(async (input: { recipient_jid: string; content: string }) => {
  void input
})

vi.mock('@/hooks/use-send-message', () => ({
  useSendMessage: (options: { onSuccess?: (id: string) => void } = {}) => ({
    mutateAsync: async (input: { recipient_jid: string; content: string }) => {
      const result = await mutateAsync(input)
      options.onSuccess?.('sent-1')
      return result
    },
    isPending: false,
  }),
}))

const { SendMessageDialog } = await import('@/components/ui/send-message-dialog')

/**
 * The message that leaves the dialog is the one typed, trimmed, to the recipient it was opened for.
 *
 * Red if the textarea stops being the form's field - the dialog would then send whatever an earlier
 * draft left behind, which is the same silent failure as the date field keeping a stale day.
 */
describe('the send message dialog', () => {
  afterEach(cleanup)

  it('sends the typed text to the recipient the dialog was opened for', async () => {
    mutateAsync.mockClear()

    render(
      <SendMessageDialog
        open
        onOpenChange={() => {}}
        recipientJid="201000000000@s.whatsapp.net"
        recipientName="صيدلية النور"
      />,
    )

    const textarea = screen.getByPlaceholderText('Type your message...')
    fireEvent.change(textarea, { target: { value: '  هل العرض متاح؟  ' } })

    fireEvent.click(screen.getByText('Send'))

    await waitFor(() => expect(mutateAsync).toHaveBeenCalledTimes(1))

    // The send carries a key, so a retry of this compose returns the first result instead of sending
    // the pharmacy the same message twice. Red if the key stops being passed.
    const sent = mutateAsync.mock.calls[0]?.[0] as { recipient_jid: string; content: string; reference_id?: string }

    expect(sent.recipient_jid).toBe('201000000000@s.whatsapp.net')
    expect(sent.content).toBe('هل العرض متاح؟')
    expect(typeof sent.reference_id).toBe('string')
    expect(sent.reference_id?.length).toBeGreaterThan(8)
  })

  it('will not send an empty message', async () => {
    mutateAsync.mockClear()

    render(<SendMessageDialog open onOpenChange={() => {}} recipientJid="201000000000@s.whatsapp.net" />)

    const send = screen.getByText('Send').closest('button')
    expect(send?.disabled).toBe(true)
  })
})
