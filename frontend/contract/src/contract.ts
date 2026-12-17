import { oc } from '@orpc/contract'
import { z } from 'zod'

/**
 * The single definition of the API the Rust server implements and the React app calls.
 * Every path here is a route in server/src/routes/api.rs; src/check-against-server.ts proves
 * the running server still matches these schemas.
 */

/** The envelope every list route answers with: one page of rows and how many rows there are. */
export const Paginated = <Item extends z.ZodTypeAny>(item: Item) =>
  z.object({
    data: z.array(item),
    total: z.number().int(),
    per_page: z.number().int(),
    current_page: z.number().int(),
    last_page: z.number().int(),
  })

/** What a list route reads from its query string. `page` is 1-based. */
export const PageInput = z.object({
  page: z.number().int().min(1).optional(),
  per_page: z.number().int().min(1).max(100).optional(),
})

export const Message = z.object({
  id: z.number().int(),
  external_id: z.string(),
  provider_message_id: z.string(),
  direction: z.string(),
  peer: z.string(),
  chat: z.string(),
  sender: z.string().nullable(),
  sender_number: z.string().nullable(),
  sender_jid: z.string().nullable(),
  group_name: z.string().nullable(),
  kind: z.string(),
  state: z.string().nullable(),
  body: z.string().nullable(),
  media_mime: z.string().nullable(),
  media_size_bytes: z.number().int().nullable(),
  media_file_name: z.string().nullable(),
  media_refused: z.string().nullable(),
  media_path: z.string().nullable(),
  media_bytes: z.number().int().nullable(),
  media_error: z.string().nullable(),
  sent_at: z.string().nullable(),
  created_at: z.string(),
  updated_at: z.string(),
})

export const Offer = z.object({
  id: z.number().int(),
  message_id: z.number().int(),
  medication_name: z.string(),
  quantity: z.string().nullable(),
  price: z.string().nullable(),
  expiry: z.string().nullable(),
  status: z.enum(['active', 'matched', 'expired', 'withdrawn']),
  reading_id: z.number().int().nullable(),
  confidence: z.number().int().min(0).max(100),
  created_at: z.string(),
  updated_at: z.string(),
})

export const Request = z.object({
  id: z.number().int(),
  message_id: z.number().int(),
  medication_name: z.string(),
  quantity: z.string().nullable(),
  target_price: z.string().nullable(),
  status: z.enum(['active', 'matched', 'fulfilled', 'withdrawn']),
  reading_id: z.number().int().nullable(),
  confidence: z.number().int().min(0).max(100),
  created_at: z.string(),
  updated_at: z.string(),
})

export const contract = {
  messages: {
    list: oc.route({ method: 'GET', path: '/api/messages' }).output(z.array(Message)),
  },
  offers: {
    list: oc
      .route({ method: 'GET', path: '/api/offers' })
      .input(PageInput)
      .output(Paginated(Offer)),
  },
  requests: {
    list: oc
      .route({ method: 'GET', path: '/api/requests' })
      .input(PageInput)
      .output(Paginated(Request)),
  },
}

export type Contract = typeof contract
export type Message = z.infer<typeof Message>
export type Offer = z.infer<typeof Offer>
export type Request = z.infer<typeof Request>
