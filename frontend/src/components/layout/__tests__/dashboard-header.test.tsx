// @vitest-environment jsdom
import { cleanup, render } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'

/**
 * The header names the person the session belongs to, and never a constant.
 *
 * The third case is the one that matters in production and the one nobody writes: the request for
 * the session fails, and the header must not quietly fall back to a plausible-looking name. Red if
 * a literal ever comes back into the layout - the whole point is that "Admin User" is worse than an
 * empty space, because a wrong number gets checked and a wrong name gets believed.
 */
const session = {
  data: undefined as { name: string; email: string } | undefined,
  isError: false,
}

vi.mock('@/hooks/use-session', () => ({ useSession: () => session }))

const { DashboardHeader } = await import('@/components/layout/dashboard-layout')

describe('the signed-in name in the header', () => {
  afterEach(cleanup)

  it('prints the session name with the address beneath it', () => {
    session.data = { name: 'Sabry Awad', email: 'sabry@example.com' }
    session.isError = false
    const { container } = render(<DashboardHeader />)
    expect(container.textContent).toContain('Sabry Awad')
    expect(container.textContent).toContain('sabry@example.com')
  })

  it('falls back to the address when the session holds no name', () => {
    session.data = { name: '', email: 'sabry@example.com' }
    session.isError = false
    const { container } = render(<DashboardHeader />)
    expect(container.textContent).toContain('sabry@example.com')
    expect(container.textContent).not.toContain('Sabry Awad')
  })

  it('shows no name at all when the session cannot be read', () => {
    session.data = undefined
    session.isError = true
    const { container } = render(<DashboardHeader />)
    expect(container.textContent).not.toContain('Admin User')
    expect(container.textContent).not.toContain('sabry@example.com')
  })
})
