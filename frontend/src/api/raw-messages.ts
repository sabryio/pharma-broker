import type { Message, MessageRow } from '@contract/contract'
import { contract } from './contract'
import type { ApiResponse } from '@/schema/api'
import type {
  RawMessage,
  RawMessageParams,
  ReprocessResponse,
} from '@/schema/raw-message'

const NIL_UUID = '00000000-0000-0000-0000-000000000000'

/**
 * One row of the message log, in the shape the raw-messages page renders. The rewrite has no
 * participant or group table yet and no processed flag on the row, so those are honest empties:
 * `status` says unknown rather than guessing, and the counts are zero because nothing counts them.
 */
function toRawMessage(row: Message | MessageRow): RawMessage {
  return {
    id: String(row.id),
    externalId: row.external_id ?? null,
    content: row.body ?? '',
    timestamp: row.sent_at ?? row.created_at,
    processedAt: null,
    error: row.media_error ?? row.send_error ?? null,
    replyToId: null,
    replyToContent: null,
    replyToSender: null,
    createdAt: row.created_at,
    participantId: NIL_UUID,
    participantName: row.sender_number ?? row.sender ?? null,
    participantJid: row.sender_jid ?? row.sender ?? null,
    groupId: NIL_UUID,
    groupName: row.group_name ?? null,
    groupJid: row.chat ?? null,
    offerCount: 0,
    requestCount: 0,
    // Computed from the reading that exists, never stored: a message is processed when one does.
    // The detail route answers a bare row, so it cannot say.
    status:
      'processed' in row
        ? row.reading_error
          ? 'error'
          : row.processed
            ? 'processed'
            : 'unprocessed'
        : 'unprocessed',
  }
}

// =============================================================================
// Types for Bulk Operations
// =============================================================================

/**
 * Individual failure in a bulk operation
 */
export interface BulkOperationFailure {
  id: string
  error: string
}

/**
 * Response from bulk operations containing succeeded and failed items
 */
export interface BulkOperationResult {
  succeeded: string[]
  failed: BulkOperationFailure[]
}

// =============================================================================
// Query Functions
// =============================================================================

/**
 * Fetch paginated raw messages from the API with optional filters
 */
export async function getRawMessages(
  params: RawMessageParams = {},
): Promise<ApiResponse<RawMessage[]>> {
  const {
    limit = 20,
    offset = 0,
    search,
    status,
    sort_by,
    sort_order,
    start_date,
    end_date,
  } = params

  const queryParams: Record<string, string | number> = { limit, offset }

  if (search) queryParams.search = search
  if (status && status !== 'all') queryParams.status = status
  if (sort_by) queryParams.sort_by = sort_by
  if (sort_order) queryParams.sort_order = sort_order
  if (start_date) queryParams.start_date = start_date
  if (end_date) queryParams.end_date = end_date

  // The list route pages by page number and narrows by search and sort. Status and dates are not
  // on the contract yet: a status needs the row to carry a processed flag it does not have.
  const page = Math.floor(offset / Math.max(1, limit)) + 1
  const result = await contract().messages.list({
    page,
    per_page: limit,
    search: search || undefined,
    sort: sort_order === 'asc' ? 'asc' : 'desc',
  })

  return {
    success: true,
    data: result.data.map(toRawMessage),
    error: null,
    meta: { total: result.total, limit, offset },
  }
}

/**
 * Fetch a single raw message by ID for detail view
 */
export async function getRawMessage(
  id: string,
): Promise<ApiResponse<RawMessage>> {
  const row = await contract().messages.get({ message: Number(id) })

  return { success: true, data: toRawMessage(row), error: null }
}

// =============================================================================
// Single Message Operations
// =============================================================================

/**
 * Reprocess a single raw message through the parsing pipeline
 * Triggers AI parsing inline and returns the result with item counts
 */
export async function reprocessMessage(
  id: string,
): Promise<ApiResponse<ReprocessResponse>> {
  const result = await contract().messages.reparse({ message: Number(id) })

  // The re-read is queued, not run in the request: the page refetches rather than reading counts
  // out of an answer that cannot have them yet.
  return { success: result.queued, data: null, error: null }
}

/**
 * Delete a single raw message
 * Will fail with 409 Conflict if the message has associated offers or requests
 */
export async function deleteMessage(id: string): Promise<ApiResponse<void>> {
  // The server answers 409 when the reading produced an offer or a request, and the page shows that
  // as "this message is behind work that exists".
  await contract().messages.delete({ message: Number(id) })

  return { success: true, data: null, error: null }
}

/**
 * Update message status (mark as processed)
 * Only 'processed' status is currently supported
 */
export async function updateMessageStatus(
  _id: string,
  _status: 'processed',
): Promise<ApiResponse<RawMessage>> {
  throw new Error('`marking a message processed is not on the contract yet`')

}

// =============================================================================
// Bulk Operations
// =============================================================================

/**
 * Bulk reprocess multiple raw messages
 * Returns per-item status for each message
 */
export async function bulkReprocessMessages(
  _ids: string[],
): Promise<ApiResponse<BulkOperationResult>> {
  throw new Error('`bulk re-read is not on the contract yet`')

}

/**
 * Bulk delete multiple raw messages
 * Messages with associated offers/requests will fail individually
 * Returns per-item status for each message
 */
export async function bulkDeleteMessages(
  _ids: string[],
): Promise<ApiResponse<BulkOperationResult>> {
  throw new Error('`bulk delete is not on the contract yet`')

}

/**
 * Bulk mark multiple messages as processed
 * Already processed messages will fail individually
 * Returns per-item status for each message
 */
export async function bulkMarkProcessed(
  _ids: string[],
): Promise<ApiResponse<BulkOperationResult>> {
  throw new Error('`bulk mark processed is not on the contract yet`')

}

/**
 * Get all failed message IDs for auto-reprocess
 * Returns array of message IDs with error status
 */
export async function getFailedMessageIds(): Promise<ApiResponse<string[]>> {
  throw new Error('`the failed-message list is not on the contract yet`')

}
