# Tasks — Vaccinations

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **VX-T1 (M, clinical) — The pure rules.** **Done 2026-12-24:** the safety crate (`schedule`, `screen`, `vial`, `trace`). ([spec](spec/index.md), H-001, H-002, H-003, H-004, H-005, H-006, H-007). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [x] **VX-T5 (M, clinical) — The first published content.** **Done 2026-12-24:** `content/uk.rs`, and the ages and intervals that it needs in `schedule` (VX-7, VX-8, VX-9, H-008). **Not done:** no clinician has reviewed it (VX-T2).
- [ ] **VX-T2 (S, clinical, needs a clinician) — Choose and read the sources.** The UK's documents are named and read (VX-T5); nobody has reviewed them. **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (VX-OQ-1).
- [ ] **VX-T3 (M) — A service of its own.** **Not needed by the record (2026-12-24):** its service uses the crate directly (RC-5). Left open for anybody who wants the rules without the record. Axum and `axa`, stateless, loopback only, on the stack of the intensive care unit module. **Acceptance:** a spec first; a test through the real router for every refusal; an outage is never shown as a result.
- [ ] **VX-T4 (M) — A UI of its own.** **The record's clinician UI has a section (RC-5, 2026-12-24).** Left open as VX-T3 is. SvelteKit 3 on the Lily Design System. **Acceptance:** a blank field is never sent as a value; every Unknown is shown as unknown; axe clean in light and dark.
