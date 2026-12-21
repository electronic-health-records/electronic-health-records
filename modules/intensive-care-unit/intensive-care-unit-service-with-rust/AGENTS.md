# AGENTS.md — intensive-care-unit (service)

Read [`spec/index.md`](spec/index.md) and the module's [`AGENTS.md`](../AGENTS.md) first.

- **Stateless.** Nothing is stored; no patient value or identifier is logged or put in a refusal.
- **Loopback only** until callers are authenticated: `ICU_BIND` must be a loopback address. Do not relax that check.
- **Never version the path.** The API is versioned by the `Accepts-version` header; only `/api` is.
- **No rule lives here.** Scores, screens and the charting rule are the scores crate's; a route only decodes, calls and encodes. A threshold change is a change there, with its tests.
- **A decoded value is not a checked one.** The crate's types come through serde and skip their constructors; the crate counts a blank reason as unrecorded for that reason.
- Settings are `ICU_*` environment variables, read once at start through `Config::from_lookup`. axa's own settings are fixed in `app::plumbing`, so no variable can open CORS.
- The lint block in `src/lib.rs` denies unchecked arithmetic, `unwrap`, indexing and `as` outside tests; do not weaken it.
- Update the module's hazard log in the same commit as any change to an answer.
