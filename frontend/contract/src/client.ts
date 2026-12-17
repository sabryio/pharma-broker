import type { ContractRouterClient } from '@orpc/contract'
import { createORPCClient } from '@orpc/client'
import { OpenAPILink } from '@orpc/openapi/fetch'

import { contract } from './contract.js'

/** The typed client every page uses. Nothing in the app calls the server any other way. */
export function createClient(
  baseUrl: string,
  options: { fetch?: typeof fetch } = {},
): ContractRouterClient<typeof contract> {
  return createORPCClient<ContractRouterClient<typeof contract>>(
    new OpenAPILink(contract, { origin: baseUrl, fetch: options.fetch }),
  )
}
