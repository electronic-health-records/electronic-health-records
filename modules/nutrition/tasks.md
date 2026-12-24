# Tasks — Nutrition

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **NU-T1 (M, clinical) — The pure rules.** **Done 2026-12-24:** the safety crate (`screening`, `weight`, `diet`, `intake`, `tube`). ([spec](spec/index.md), H-001, H-002, H-003, H-004, H-005, H-006). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [x] **NU-T5 (M, clinical) — Published criteria for malnutrition.** **Done 2026-12-24:** `criteria` and the GLIM figures in `content` (NU-7, NU-8, H-007). **Not done:** no clinician has reviewed them (NU-T2); no screening tool (NU-OQ-1).
- [ ] **NU-T2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (NU-OQ-1).
- [ ] **NU-T3 (M) — A service.** Axum and `axa`, stateless, loopback only, on the stack of the intensive care unit module. **Acceptance:** a spec first; a test through the real router for every refusal; an outage is never shown as a result.
- [ ] **NU-T4 (M) — A UI.** SvelteKit 3 on the Lily Design System. **Acceptance:** a blank field is never sent as a value; every Unknown is shown as unknown; axe clean in light and dark.
