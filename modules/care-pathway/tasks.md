# Tasks — Care Pathway

`[x]` means verified, not intended. NOT FOR CLINICAL USE. The entity's own backlog, from the repository it was copied from, is [spec/13-tasks.md](spec/13-tasks.md); it keeps its own identifiers and was not renumbered.

- [x] **CP-1 (L) — Copy and integrate.** **Done 2026-12-21:** see the [CHANGELOG](CHANGELOG.md) for what was changed and what was run. **Not done:** see its last bullet.
- [ ] **CP-2 (M) — Run the database suites.** **Acceptance:** the service's ignored tests run against PostgreSQL 19 (`compose.test.yaml`) and their result is recorded; H-003 to H-005 are then backed by a run, not only by a test that exists.
- [ ] **CP-3 (M, clinical, needs a clinician) — Review the matching.** **Acceptance:** a named clinical informatician reviews the component weights, the thresholds and the sensitive-code list against a source; `reviewed_by` is theirs to set, not ours.
- [ ] **CP-4 (M) — Cut the federation out of the documents.** The spec still describes services that are not here (link graph, event bus, authentication service). **Acceptance:** each such section says what is present, or is removed; no link or claim depends on a missing repository.
- [ ] **CP-5 (S, decision) — Does the record use it?** Same shape as ICU-OQ-4 and OQ-PA1. **Acceptance:** a decision; if it joins, the record reads pathway identities by `EntityRef`, not a copy.
- [ ] **CP-6 (M) — Sign-in.** The service verifies PASETO tokens from an authentication service that is not here. **Acceptance:** a decision on which identity provider this repository's modules share, and a test through the real router.
- [ ] **CP-7 (S) — Browser tests and the container image.** **Acceptance:** the UI's Playwright suite runs under a gate, and `podman build` of the `Containerfile` is recorded.
- [ ] **CP-9 (M) — Checked arithmetic.** The service has 53 hits against `spec/rust-checked-arithmetic` (42 `saturating_*`/`wrapping_*`, 11 environment or parse fallbacks that hide an error), held by file and rule in `scripts/check-checked-arithmetic.py` (`KNOWN`, `CPS`). **Acceptance:** each is rewritten with checked arithmetic and a reported error, and its line in `KNOWN` is removed; the list only shrinks.
- [ ] **CP-8 (S) — Hosted CI for the module.** **Acceptance:** the `cpw` jobs have run on GitHub and the result is recorded.
