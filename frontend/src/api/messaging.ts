import { contractClient } from './contract'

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
 * Response from send message operation
 */
export interface SendMessageResponse {
  /** Whether the message was sent successfully */
  success: boolean
  /** Message ID on success */
  message_id?: string
  /** Why it failed, in words the screen can show */
  error?: string
  /** Why it failed, as a code: unauthorized, session_gone, bad_request, rate_limited, unavailable, failed */
  code?: string
}

/**
 * Send a WhatsApp message through the contract. The session key never leaves the server; the
 * server records the outcome on a message row, so "did it go?" is answered from that row.
 */
export async function sendMessage(
  request: SendMessageRequest,
): Promise<SendMessageResponse> {
  const result = await contractClient.messages.send({
    to: request.recipient_jid,
    text: request.content,
    idempotency_key: request.reference_id,
  })

  if (result.error_code) {
    return { success: false, code: result.error_code, error: result.detail ?? result.error_code }
  }

  return { success: true, message_id: result.message_id ?? result.whatsclaw_id ?? undefined }
}
