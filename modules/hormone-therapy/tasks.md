# Tasks — Hormone therapy

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **HMT-1 (M, clinical) — The pure rules.** **Done 2026-12-26:** `companion`: whether a hormone that must not be taken alone has its companion beside it; `sample`: whether a blood sample for a hormone level was taken at the right time after a dose that had settled ([spec](spec/index.md), H-001, H-002, H-003). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **HMT-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (HMT-OQ-1).
- [ ] **HMT-3 (M, clinical) — Decide what the record uses.** **Acceptance:** a clinician says which of these rules the record should call and where; the record's specification and hazard log change in the same commit.
