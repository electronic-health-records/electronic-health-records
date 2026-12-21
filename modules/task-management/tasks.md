# Tasks — Task management and handover

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **TM-1 (M, clinical) — The pure rules.** **Done 2026-12-21:** the tasks crate (`workflow`: validation and checked moves; `due`: the deadline state and an overdue count that says how many more could be; `handover`: acknowledgement and urgent items past a deadline). ([spec](spec/index.md), H-001, H-002, H-003, H-004, H-005, H-006). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **TM-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (TM-OQ-1).
- [ ] **TM-3 (M) — A service.** Axum and `axa`, stateless, loopback only, on the stack of the intensive care unit module. **Acceptance:** a spec first; a test through the real router for every refusal; an outage is never shown as a result.
- [ ] **TM-4 (M) — A UI.** SvelteKit 3 on the Lily Design System. **Acceptance:** a blank field is never sent as a value; every Unknown is shown as unknown; axe clean in light and dark.
- [ ] **TM-5 (S) — Hosted CI for the module.** **Acceptance:** the `mods` job has run on GitHub and its result is recorded; until then the module's gates have only run on one machine.
