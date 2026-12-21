// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'

const session = vi.hoisted(() => ({
  current: { isSuccess: false, data: undefined as unknown },
}))

vi.mock('@/hooks/use-session', () => ({
  useSession: () => session.current,
}))

const { SessionStrip } = await import('@/components/layout/session-strip')

/**
 * The strip is up on every screen when the shop cannot send, and only then.
 *
 * Red if it renders before the server has answered: a false alarm on every page load teaches people
 * to ignore the strip, and then the real one goes unread. Red if it grows a dismiss control: the
 * session is still down after somebody clicks it, and the next person to walk in would not know.
 */
const dropped = {
  name: 'صيدلي',
  email: 'test@example.com',
  whatsclaw_configured: true,
  whatsclaw_status: 'disconnected',
  whatsclaw_reason: 'logged_out',
  whatsclaw_since: new Date().toISOString(),
  whatsclaw_source: 'event',
}

describe('the session strip', () => {
  afterEach(() => {
    cleanup()
    session.current = { isSuccess: false, data: undefined }
  })

  it('says nothing while the session is still being asked about', () => {
    render(<SessionStrip />)

    expect(screen.queryByRole('status')).toBeNull()
  })

  it('says nothing when the session is connected', () => {
    session.current = { isSuccess: true, data: { ...dropped, whatsclaw_status: 'connected', whatsclaw_reason: null } }

    render(<SessionStrip />)

    expect(screen.queryByRole('status')).toBeNull()
  })

  it('says why, in words, when the session dropped', () => {
    session.current = { isSuccess: true, data: dropped }

    render(<SessionStrip />)

    const strip = screen.getByRole('status')

    expect(strip.textContent).toContain('the phone signed out of WhatsApp')
    expect(strip.textContent).toContain('just now')
    expect(strip.textContent).not.toContain('logged_out')
  })

  it('cannot be dismissed, because dismissing it reconnects nothing', () => {
    session.current = { isSuccess: true, data: dropped }

    render(<SessionStrip />)

    expect(screen.queryByRole('button')).toBeNull()
  })
})
