# Tasks — Gynaecology

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **GYN-1 (M, clinical) — The pure rules.** **Done 2026-12-24:** `pregnancy`: pregnant, not pregnant until a time, or may be; `recall`: when the next screening test is due, from the last one that could be read ([spec](spec/index.md), H-001, H-002, H-003). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **GYN-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (GYN-OQ-1).
- [ ] **GYN-3 (M, clinical) — Decide what the record uses.** **Acceptance:** a clinician says which of these rules the record should call and where; the record's specification and hazard log change in the same commit.
