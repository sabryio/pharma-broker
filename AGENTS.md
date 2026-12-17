# Working on pharma-broker

## Layout

- `server/` - the Rust rewrite (Laravel for Rust 0.4.0, library crate `app`).
- `frontend/` - the React app the user keeps: its pages, components and theme stay as they are.
- `frontend/contract/` - the oRPC contract: the single definition of every route the server
  answers and the app calls.

## CODE-QUALITY

- `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings` are clean before a
  slice counts as done.
- No dead code and no unused dependency: a slice that makes a name or a crate unused removes it in
  the same slice, and `Cargo.toml` has no dependency nothing imports.
- The bar is `cargo test` across all targets, never `--lib`, and the whole `vitest run`, never one
  file: a slice is not green until the entire suite is. `--lib` once hid an integration test
  asserting a retired table and a route the rewrite had dropped.
- Every test must be able to fail. Say for each new test what would make it red; if you cannot name
  that, the test is decoration and does not go in.
- No rule in two places: if the same logic exists in the domain and in SQL, or in a handler and in
  a guard, the slice that touches it collapses it to one place and says where.
- Migrations are edited in place - never added, never deleted - and the schema is 3NF with no
  column nothing reads.
- No English sentence from the Rust API: codes plus parameters on the wire, Arabic and English text
  in the web layer.
- Nothing half-wired: if a route, a screen or a field cannot work yet, it gets a function that says
  so, or it does not exist. A stub that pretends to work is worse than an absent one.

## Types: zod owns the shape

- A shape is defined once, in `frontend/contract/src/contract.ts`, as a zod schema. The TypeScript
  type is `z.infer` of that schema and is exported beside it, so the name and the shape live in the
  same place.
- A hand-written `interface` that mirrors a schema is a bug, and so is the same shape declared twice
  in two files because the second file could not see the first. Import the inferred type.
- A page may need something narrower than the wire shape - a form's draft state, a table's view model.
  That is fine when it is *derived* (`Pick`/`Omit` of the inferred type plus the page's own fields)
  and the file says what it is. It is not fine when it restates the wire shape under a new name.
- Two carve-outs, both deliberate:
  - the discriminated unions in the legacy `schema/match-review.ts` and `schema/supervision.ts` are
    written out rather than inferred while those screens are still to be rewritten - they are clearer
    that way, and they are not ours to reshape until the screen moves to the contract;
  - third-party shapes (the TanStack table column defs, the router's generated `routeTree`) are not
    ours to infer.

## Ground truth

- The whatsclaw contract documents in `docs/whatsclaw/` are the only source for whatsclaw shapes.
- The whatsclaw session key stays on the server: media goes to the browser through
  `/media/messages/{message}`, never from the gateway, and the send path reads its key from config.
- No secret in the tree.
