import type { ReactNode } from 'react'
import { AppSidebar } from './app-sidebar'
import { SessionStrip } from './session-strip'
import { User } from 'lucide-react'
import { ScrollArea } from '@/components/ui/scroll-area'
import { useSession } from '@/hooks/use-session'

interface DashboardLayoutProps {
  children: ReactNode
}

export function DashboardLayout({ children }: DashboardLayoutProps) {
  return (
    <div className="flex h-screen w-full overflow-hidden bg-background network-bg">
      {/* Fixed Sidebar - uses h-screen internally, stays fixed */}
      <AppSidebar />

      {/* Main content area - flex-1 with min-h-0 enables proper overflow */}
      <div className="flex flex-1 flex-col min-h-0 min-w-0">
        {/* Fixed Header */}
        <DashboardHeader />

        {/* The shop's WhatsApp, on every screen, when it is not working. */}
        <SessionStrip />

        {/* Scrollable content area with custom ScrollArea */}
        <ScrollArea className="flex-1 min-h-0">
          <main className="p-6">{children}</main>
        </ScrollArea>
      </div>
    </div>
  )
}

/**
 * The header holds the signed-in person and nothing else.
 *
 * It used to hold a search box and a notification bell as well. Neither did anything: the box had no
 * state and no handler, and the bell was a button with a permanent amber dot on it and no handler at
 * all. A control that looks like a feature and does nothing is worse than a missing one, because the
 * person using it concludes the app is broken rather than that the feature is not built yet. Both are
 * gone until there is something behind them - a server-side search for the box, a notifications
 * source for the bell - and the record of why is in the commit that removed them.
 */
export function DashboardHeader() {
  const session = useSession()

  // The name the server holds for the session, or the address it was signed in with. A constant here
  // would be a person on a screen that nobody checks, which is worse than a blank.
  const name = session.data?.name?.trim() || session.data?.email?.trim() || ''
  const detail = session.data?.name?.trim() ? (session.data?.email?.trim() ?? '') : ''

  const userProfile: UserProfile = {
    name,
    detail,
    icon: User,
  }

  return (
    <header className="shrink-0 h-16 border-b border-border bg-background/80 backdrop-blur-sm flex items-center justify-end px-6 sticky top-0 z-10">
      <UserBlock {...userProfile} />
    </header>
  )
}

interface UserProfile {
  name: string
  detail: string
  icon: React.ComponentType<{ className?: string }>
}

function UserBlock({ name, detail, icon: Icon }: UserProfile) {
  return (
    <div className="flex items-center gap-3 pl-4 border-l border-border">
      <div className="text-right">
        {name && <p className="text-sm font-medium text-foreground">{name}</p>}
        {detail && <p className="text-xs text-muted-foreground">{detail}</p>}
      </div>

      <div className="w-9 h-9 rounded-full bg-linear-to-br from-teal/20 to-emerald/20 border border-teal/30 flex items-center justify-center">
        <Icon className="w-4 h-4 text-teal" />
      </div>
    </div>
  )
}
