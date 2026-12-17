import { contract } from './contract'
import type { AiHealth } from '@contract/contract'

export type { AiHealth }

/**
 * The reader's state, as the server computes it: whether a model is configured, which one, and the
 * last attempt beside the last success.
 *
 * There is no circuit breaker, retry queue or success rate here, because the server does not compute
 * them - those were the Go bridge's machinery, and the rewrite queues a reading instead. A figure
 * the server cannot produce does not belong on the screen.
 */
export async function getAiHealth(): Promise<AiHealth> {
  return contract().ai.health()
}
