import type { SendResult } from '@contract/contract'

import { contract } from './contract'

/**
 * Request body for sending a WhatsApp message
 */
export interface SendMessageRequest {
  /** The number or JID to send to, as the operator typed it */
  recipient_jid: string
  /** Message content to send */
  content: string
  /** Optional key so a repeated request does not send twice */
  reference_id?: string
}

/**
 * What the send screen reports. It is the contract's `SendResult` narrowed to what the toast shows -
 * the message id comes from the server, and success/error/code are the page's own reading of it.
 */
export type SendMessageResponse = Pick<SendResult, 'message_id'> & {
  success: boolean
  error?: string
  code?: string
}

/**
 * Send a WhatsApp message through the contract. The session key never leaves the server; the
 * server records the outcome on a message row, so "did it go?" is answered from that row.
 */
export async function sendMessage(
  request: SendMessageRequest,
): Promise<SendMessageResponse> {
  const result = await contract().messages.send({
    to: request.recipient_jid,
    text: request.content,
    idempotency_key: request.reference_id,
  })

  if (result.error_code) {
    return { success: false, code: result.error_code, error: result.detail ?? result.error_code }
  }

  return { success: true, message_id: result.message_id ?? result.whatsclaw_id ?? undefined }
}
