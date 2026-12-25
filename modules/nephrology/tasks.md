# Tasks — Nephrology

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **NEP-1 (M, clinical) — The pure rules.** **Done 2026-12-25:** `rise`: whether a kidney marker has risen from the patient's own usual value, by the caller's stages; `dialysis`: when the last whole session was, and whether the next is overdue ([spec](spec/index.md), H-001, H-002, H-003). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **NEP-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (NEP-OQ-1).
- [ ] **NEP-3 (M, clinical) — Decide what the record uses.** **Acceptance:** a clinician says which of these rules the record should call and where; the record's specification and hazard log change in the same commit.
