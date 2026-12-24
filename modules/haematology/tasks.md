# Tasks — Haematology

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **HAE-1 (M, clinical) — The pure rules.** **Done 2026-12-24:** `group`: whether a blood group is confirmed by samples taken apart; `unit`: everything against giving one unit to one patient now ([spec](spec/index.md), H-001, H-002, H-003, H-004). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **HAE-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (HAE-OQ-1).
- [ ] **HAE-3 (M, clinical) — Decide what the record uses.** **Acceptance:** a clinician says which of these rules the record should call and where; the record's specification and hazard log change in the same commit.
