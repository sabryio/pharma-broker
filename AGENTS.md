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

## Ground truth

- The whatsclaw contract documents in `docs/whatsclaw/` are the only source for whatsclaw shapes.
- The whatsclaw session key stays on the server: media goes to the browser through
  `/media/messages/{message}`, never from the gateway, and the send path reads its key from config.
- No secret in the tree.
