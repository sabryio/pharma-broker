> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Decisions

## Serving and authentication (item 12, decided)

The SPA is served by the same Laravel application as the API, on one origin. So:

- The session cookie is the credential: `SameSite=Lax`, `HttpOnly`, `Secure` in production.
- State-changing routes carry CSRF.
- No token machinery. Tokens only become the answer if a separate mobile or third-party client
  appears, and that is a new decision, not a change to this one.

Consequence for the slices that follow: `/api/*` goes behind the session guard, and the SPA calls it
same-origin, so the Vite dev proxy (`/api` to the Rust server) stands in for that origin in
development.

## Retiring the listings table (slice 0r)

`listings` duplicated `offers` and `requests` row for row and nothing read it. Removing a table
means removing the migration that creates it, because corrective migrations are forbidden; so
`2026_12_17_000001_create_listings_table.rs` is deleted rather than emptied. This is the only case
where the in-place rule and the no-corrective-migration rule point at deleting a migration file, and
it is recorded here so a later reader does not read it as drift.
