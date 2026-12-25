# Tasks — Physiology

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **PHY-1 (M, clinical) — The pure rules.** **Done 2026-12-25:** `reading`: whether one measurement can be used, has to be checked or is missing; `posture`: whether a value fell when somebody stood up ([spec](spec/index.md), H-001, H-002, H-003). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **PHY-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (PHY-OQ-1).
- [ ] **PHY-3 (M, clinical) — Decide what the record uses.** **Acceptance:** a clinician says which of these rules the record should call and where; the record's specification and hazard log change in the same commit.
