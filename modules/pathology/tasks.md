# Tasks — Pathology

`[x]` means verified, not intended. NOT FOR CLINICAL USE.

- [x] **PTH-1 (M, clinical) — The pure rules.** **Done 2026-12-24:** `dataset`: what a report still lacks, with items that apply only if another says so; `versions`: the version that counts, and who has read only an older one ([spec](spec/index.md), H-001, H-002, H-003). **Not done:** no clinician reviewed any rule; no clinical content is built in.
- [ ] **PTH-2 (S, clinical, needs a clinician) — Choose and read the sources.** **Acceptance:** each source for the data a site would load is named, read and reviewed by a named clinician; `reviewed_by` is theirs to set, not ours (PTH-OQ-1).
- [ ] **PTH-3 (M, clinical) — Decide what the record uses.** **Acceptance:** a clinician says which of these rules the record should call and where; the record's specification and hazard log change in the same commit.
