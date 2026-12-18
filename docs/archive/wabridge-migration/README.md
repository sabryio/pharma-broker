> **This describes a system that no longer exists in this tree.** `core/`, `bridge/` and the compose
> that ran them were deleted in `efa50aa`. The document is kept as the record of the design it was
> written for, not as a description of what runs now.

# Why the Go bridge went, kept from the branch that wrote it

These five documents came from the branch `feature/wabridge-http-migration`, which held a single
commit (`d90b24e`, 2026-08-26) of review work on the original architecture. The branch is deleted;
the documents are here because they are the only written record of why the gRPC bridge was replaced
by whatsclaw over HTTP, and a clean branch list is worth less than that record.

Read them as history, not as current documentation:

- `01-current-architecture.md` and `02-grpc-usage-inventory.md` describe the tree **before** the
  rewrite - the Go bridge, its gRPC surface, and the services it talked to. None of that code exists
  now.
- `03-migration-plan-wabridge.md` is the plan that became the whatsclaw contract the current server
  implements (`server/src/http/handlers/whatsclaw_webhooks.rs`, `server/src/services/whatsclaw_send.rs`).
- `04-code-quality-findings.md` and `05-roadmap.md` are findings and intentions from the same review;
  some of them the rewrite has since answered, some it has not.

If a decision here is still load-bearing, restate it in `AGENTS.md` next to the code it governs
rather than citing these files: an archive explains where something came from, it does not tell
anyone what to do.
