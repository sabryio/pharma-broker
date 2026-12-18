// Processed Items Dialog Component
import { useState, useEffect } from 'react'
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Badge } from '@/components/ui/badge'
import { ScrollArea } from '@/components/ui/scroll-area'
import { Separator } from '@/components/ui/separator'
import { Package, ShoppingCart, Loader2 } from 'lucide-react'
import type { RawMessage } from './types'
import type { Offer, Request } from '@contract/contract'
import { contract } from '@/api/contract'
import { statusLabel } from '@/lib/status'

interface ProcessedItemsDialogProps {
  message: RawMessage | null
  onClose: () => void
}

/**
 * What the post stated: how many and in what, at what price, expiring when.
 *
 * Each chip carries the words the value was taken from in its title, so a price a reviewer doubts
 * can be read back in the sentence the model read it in without opening the raw post. A value the
 * post never stated has no chip at all: the card prints nothing rather than a zero or an empty
 * label, because "the shop named no price" and "the price is blank" are different facts.
 */
function StatedTerms({ item }: { item: Offer | Request }) {
  const quantity = [item.quantity, item.unit].filter(Boolean).join(' ')
  const chips = [
    { key: 'quantity', text: quantity, source: item.quantity_text },
    { key: 'price', text: item.price, source: item.price_text },
    { key: 'expiry', text: item.expiry, source: item.expiry_text },
  ].filter((chip) => chip.text)

  if (chips.length === 0) return null

  return (
    // A group with a name, because a row of bare numbers reads as nothing to a screen reader: the
    // name is what tells it these are the terms the post stated.
    <div role="group" aria-label="ما ذكره المنشور" className="mt-1 flex flex-wrap items-center gap-1.5">
      {chips.map((chip) => (
        <Badge
          key={chip.key}
          variant="outline"
          className="text-[10px] font-normal"
          title={chip.source ?? undefined}
        >
          {chip.text}
        </Badge>
      ))}
    </div>
  )
}

export function ProcessedItemsDialog({
  message,
  onClose,
}: ProcessedItemsDialogProps) {
  // What this post produced, read by the message id the rows carry. The dialog used to fetch
  // `/api/raw-messages/{id}/items`, a route that has never existed on this server - so the button
  // opened a panel that always said it had failed. The rows are kept with the id they belong to and
  // read only while that id is the one on screen.
  const [loaded, setLoaded] = useState<{
    id: string
    offers: Offer[]
    requests: Request[]
  } | null>(null)
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const messageId = message?.id

  useEffect(() => {
    if (messageId === undefined) return

    const id = messageId
    const messageNumber = Number(id)
    let current = true

    const load = async () => {
      setLoading(true)
      setError(null)

      try {
        const [offers, requests] = await Promise.all([
          contract().offers.list({ message_id: messageNumber, per_page: 100 }),
          contract().requests.list({ message_id: messageNumber, per_page: 100 }),
        ])

        if (current) {
          setLoaded({ id, offers: offers.data, requests: requests.data })
        }
      } catch (failure) {
        if (current) {
          setError(
            failure instanceof Error
              ? failure.message
              : 'Could not load what this message produced',
          )
        }
      } finally {
        if (current) setLoading(false)
      }
    }

    void load()

    return () => {
      current = false
    }
  }, [messageId])

  const offers = loaded && message && loaded.id === message.id ? loaded.offers : []
  const requests = loaded && message && loaded.id === message.id ? loaded.requests : []

  const formatDate = (dateStr: string) => {
    return new Date(dateStr).toLocaleString()
  }

  return (
    <Dialog open={!!message} onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="max-w-md">
        <DialogHeader>
          <DialogTitle className="text-sm font-medium">
            Processed Items
          </DialogTitle>
        </DialogHeader>

        {loading && (
          <div className="flex items-center justify-center py-8">
            <Loader2 className="w-6 h-6 animate-spin text-muted-foreground" />
          </div>
        )}

        {error && (
          <div className="text-sm text-destructive text-center py-4">
            {error}
          </div>
        )}

        {!loading && (
          <ScrollArea className="max-h-[400px]">
            <div className="space-y-4">
              {/* Offers Section */}
              {offers.length > 0 && (
                <section>
                  <div className="flex items-center gap-2 mb-2">
                    <Package className="w-4 h-4 text-emerald-600" />
                    <span className="text-xs font-medium text-muted-foreground uppercase tracking-wide">
                      Offers ({offers.length})
                    </span>
                  </div>
                  <div className="space-y-2">
                    {offers.map((item) => (
                      <div
                        key={item.id}
                        className="p-3 bg-emerald-500/5 border border-emerald-500/20 rounded-lg"
                      >
                        <div className="flex items-start justify-between gap-2">
                          <div className="flex-1 min-w-0">
                            <p className="text-sm font-medium truncate">
                              {item.medication_name}
                            </p>
                            {item.concentration && (
                              <p className="text-xs text-muted-foreground">
                                {item.concentration}
                              </p>
                            )}
                            <StatedTerms item={item} />
                          </div>
                          <Badge
                            variant="secondary"
                            className="text-[10px] shrink-0"
                          >
                            {statusLabel(item.status)}
                          </Badge>
                        </div>
                        <p className="text-[10px] text-muted-foreground mt-1">
                          {formatDate(item.created_at)}
                        </p>
                      </div>
                    ))}
                  </div>
                </section>
              )}

              {offers.length > 0 && requests.length > 0 && (
                <Separator />
              )}

              {/* Requests Section */}
              {requests.length > 0 && (
                <section>
                  <div className="flex items-center gap-2 mb-2">
                    <ShoppingCart className="w-4 h-4 text-blue-600" />
                    <span className="text-xs font-medium text-muted-foreground uppercase tracking-wide">
                      Requests ({requests.length})
                    </span>
                  </div>
                  <div className="space-y-2">
                    {requests.map((item) => (
                      <div
                        key={item.id}
                        className="p-3 bg-blue-500/5 border border-blue-500/20 rounded-lg"
                      >
                        <div className="flex items-start justify-between gap-2">
                          <div className="flex-1 min-w-0">
                            <p className="text-sm font-medium truncate">
                              {item.medication_name}
                            </p>
                            {item.concentration && (
                              <p className="text-xs text-muted-foreground">
                                {item.concentration}
                              </p>
                            )}
                            <StatedTerms item={item} />
                          </div>
                          <Badge
                            variant="secondary"
                            className="text-[10px] shrink-0"
                          >
                            {statusLabel(item.status)}
                          </Badge>
                        </div>
                        <p className="text-[10px] text-muted-foreground mt-1">
                          {formatDate(item.created_at)}
                        </p>
                      </div>
                    ))}
                  </div>
                </section>
              )}

              {offers.length === 0 && requests.length === 0 && (
                <div className="text-sm text-muted-foreground text-center py-4">
                  Nothing has been read out of this message yet.
                </div>
              )}
            </div>
          </ScrollArea>
        )}
      </DialogContent>
    </Dialog>
  )
}
