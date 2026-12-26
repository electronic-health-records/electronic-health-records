# Tasks — Chemotherapy

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **CHM-1 (M, clinical) — The pure rules.** **Done 2026-12-26:** `dose`: an ordered dose compared with the one worked out from the person's weight or body surface; `route`: whether a medicine may be given this way, by the caller's table ([spec](spec/index.md), H-001, H-002, H-003). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **CHM-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (CHM-OQ-1).
- [ ] **CHM-3 (M, clinical) — Decide what the record uses.** **Acceptance:** a clinician says which of these rules the record should call and where; the record's specification and hazard log change in the same commit.
