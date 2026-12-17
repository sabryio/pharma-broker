import type { ZodType } from 'zod'

/**
 * The first thing a contract schema objects to, as the words a field shows.
 *
 * One place turns a schema into a form validator, so a field cannot be required on the server and
 * optional on the screen: the schema the API is typed by is the schema the form is checked against,
 * and this only decides which of its messages to show first.
 */
export function firstIssue(schema: ZodType, value: unknown): string | undefined {
  const result = schema.safeParse(value)

  if (result.success) {
    return undefined
  }

  return result.error.issues[0]?.message ?? 'This value is not valid'
}
