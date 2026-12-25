# Tasks — Geriatrics

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **GRT-1 (M, clinical) — The pure rules.** **Done 2026-12-25:** `postural`: whether blood pressure falls when somebody stands up; `burden`: the points of the medicines somebody takes, added up from the caller's table ([spec](spec/index.md), H-001, H-002, H-003). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **GRT-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (GRT-OQ-1).
- [ ] **GRT-3 (M, clinical) — Decide what the record uses.** **Acceptance:** a clinician says which of these rules the record should call and where; the record's specification and hazard log change in the same commit.
