# Tasks — Paediatrics

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **PED-1 (M, clinical) — The pure rules.** **Done 2026-12-21:** the safety crate (`dose`, `select`). ([spec](spec/index.md), H-001, H-002, H-003, H-004, H-005). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **PED-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (PED-OQ-1).
- [ ] **PED-3 (M) — A service.** Axum and `axa`, stateless, loopback only, on the stack of the intensive care unit module. **Acceptance:** a spec first; a test through the real router for every refusal; an outage is never shown as a result.
- [ ] **PED-4 (M) — A UI.** SvelteKit 3 on the Lily Design System. **Acceptance:** a blank field is never sent as a value; every Unknown is shown as unknown; axe clean in light and dark.
- [ ] **PED-5 (S) — Hosted CI for the module.** **Acceptance:** the `mods` job has run on GitHub and its result is recorded; until then the module's gates have only run on one machine.
- [x] **PED-6 (S, clinical) — A new weight is compared with the last one.** **Done 2026-12-25:** `weight` ([spec](spec/index.md), H-006). **Not done:** no clinician reviewed it; how far a weight may be from the last one is open (PED-OQ-4).
- [x] **PED-7 (S, clinical) — The dose asks for the last weight.** **Done 2026-12-25:** a weight out of line gives no dose, and a dose says whether the weight was compared ([spec](spec/index.md), H-006). **Not done:** no clinician reviewed it.
