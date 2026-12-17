import { oc } from '@orpc/contract'
import { z } from 'zod'

/**
 * The single definition of the API the Rust server implements and the React app calls.
 * Every path here is a route in server/src/routes/api.rs; src/check-against-server.ts proves
 * the running server still matches these schemas.
 */

export const ListingKind = z.enum(['offer', 'request'])

export const Listing = z.object({
  id: z.number().int(),
  message_id: z.number().int(),
  kind: ListingKind,
  medication_name: z.string(),
  quantity: z.string().nullable(),
  price: z.string().nullable(),
  confidence: z.number().int().min(0).max(100),
  created_at: z.string(),
  updated_at: z.string(),
})

export const Message = z.object({
  id: z.number().int(),
  external_id: z.string(),
  session_key: z.string(),
  group_jid: z.string(),
  group_name: z.string().nullable(),
  sender_jid: z.string().nullable(),
  sender_phone: z.string().nullable(),
  sender_name: z.string().nullable(),
  content: z.string(),
  sent_unix: z.number().int().nullable(),
  created_at: z.string(),
  updated_at: z.string(),
})

export const contract = {
  listings: {
    list: oc.route({ method: 'GET', path: '/api/listings' }).output(z.array(Listing)),
  },
  messages: {
    list: oc.route({ method: 'GET', path: '/api/messages' }).output(z.array(Message)),
  },
}

export type Contract = typeof contract
export type Listing = z.infer<typeof Listing>
export type Message = z.infer<typeof Message>
