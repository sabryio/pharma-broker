import { AlertTriangle } from 'lucide-react'
import { useSession } from '@/hooks/use-session'
import { sessionNotice } from '@/lib/session-notice'

/**
 * The strip that says the shop's WhatsApp is not working, on every screen.
 *
 * It sits under the header rather than on one page because the fact is about the whole shop: the
 * screen a person happens to be on is not a reason for them to miss it. It reads the same session
 * answer the header already reads, so it costs no request of its own.
 *
 * It is not dismissible. A person who dismisses it has not reconnected anything, and the only thing
 * dismissal would achieve is that the next person to walk in does not know. If the session is down for
 * four hours, this is up for four hours, because that is what is true.
 *
 * It renders nothing until the server has answered. A strip that treats "no answer yet" as "not live"
 * flashes a false alarm on every page load, and a warning nobody can trust is worse than none.
 */
export function SessionStrip() {
  const session = useSession()

  if (!session.isSuccess) {
    return null
  }

  const data = session.data
  const notice = sessionNotice(
    {
      configured: data.whatsclaw_configured,
      status: data.whatsclaw_status,
      reason: data.whatsclaw_reason,
      since: data.whatsclaw_since,
      source: data.whatsclaw_source,
    },
    Date.now(),
  )

  if (!notice) {
    return null
  }

  return (
    <div
      role="status"
      className="shrink-0 border-b border-amber-500/30 bg-amber-500/10 px-6 py-2 text-sm text-amber-600 dark:text-amber-400"
    >
      <div className="flex items-start gap-2">
        <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
        <p>{notice}</p>
      </div>
    </div>
  )
}
