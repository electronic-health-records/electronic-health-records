# Tasks: Clinical Decision Support

From [plan.md](plan.md). Specification: [spec/index.md](spec/index.md). Sizes: S about a business day, M a few, L a business week or
more. A box is ticked only when a test or a described check confirms it. Every item that changes a message updates the
hazard log.

## Engine

- [x] **EN-1** (S, M0) NEWS2, allergy check and rules.
- [x] **EN-4** (S, M0) NEWS2 as a crate of its own, depending on serde alone.
- [x] **EN-5** (S, M1) A code that says "unknown" is no code to compare (H-005).
- [ ] **EN-2** (M, M2) Property tests and fuzzing: no panic, and removing evidence never lowers a risk.
- [ ] **EN-3** (S, M2) Mutation testing of the engine.

## CDS Hooks

- [x] **CH-0** (M, M0) Discovery, two hooks and feedback.
- [ ] **CH-1** (M, M1) Run in the CDS Hooks sandbox, which needs its origin allowed, and with electronic-health-records when its client exists.
- [ ] **CH-2** (M, M3) `order-select`.
- [ ] **CH-3** (M, M3) Suggestions and links, never `systemActions`.
- [ ] **CH-4** (S, M1) Check that feedback names a card this service issued (needs PS-1).

## Security

- [ ] **SE-1** (L, M1) Authenticate clients by signed JWT, with an allow-list of issuers and keys. Then allow other addresses.
- [ ] **SE-2** (S, M1) TLS, or a documented proxy that ends it.
- [ ] **SE-3** (S, M1) Request limits.
- [ ] **SE-4** (L, M3) Read missing data from the FHIR server, only from allow-listed addresses.
- [ ] **SE-5** (S, M1) Dependency advisories and licences checked in CI. Wired in (cargo deny, `pnpm audit`); ticked once GitHub has run it.

## Knowledge

- [ ] **KN-1** (M, M3) First real clinical rule, with a named reviewer.
- [ ] **KN-2** (M, M3) Offer data rules through a hook.
- [ ] **KN-3** (L, M3) Author, review, publish and retire rules.
- [ ] **KN-4** (L, M3) Connect a licensed drug knowledge service.
- [ ] **KN-5** (S, M1) Replace the local codes (OQ-4).

## Persistence and audit

- [ ] **PS-1** (L, M4) PostgreSQL store for feedback.
- [ ] **AU-1** (L, M1) Audit what was asked and answered, without copying the record.

## Analytics

- [ ] **AN-1** (M, M4) Override rate for each message.
- [ ] **AN-2** (S, M4) A rule for retiring a message nobody follows.

## Assurance

- [ ] **AS-1** (M, M2) Clinical review of every message and hazard by a site's Clinical Safety Officer (OQ-1).
- [ ] **AS-2** (M, M2) Medical device assessment (OQ-2).
- [ ] **AS-3** (M, M2) Usability test with clinicians.
- [ ] **AS-4** (S, M2) Settle the NEWS2 terms with the RCP (OQ-3).

## User interface

- [x] **UI-0** (M, M0) Knowledge page and NEWS2 calculator.
- [ ] **UI-1** (L, M3) Locales, each translation reviewed by a speaker.
- [x] **UI-2** (M, M3) Lily Design System controls and themes, as in electronic-health-records.
- [ ] **UI-3** (M, M1) Hook simulator: paste a request, see the cards.

## Repository

- [x] **SF-1** (S, M0) Structure, gates and documents.
- [ ] **SF-3** (S, M1) Publish the NEWS2 and engine crates. NEWS2 waits for its terms (OQ-3).
- [x] **SF-4** (S, M1) Run these gates from the repository root's workflow, hooks and Dependabot, as its other modules are.
- [ ] **SF-5** (S, M1) Test that manifests, `LICENSES/` and `LICENSE.md` agree.
- [ ] **SF-6** (S, M1) Container images, after SE-1.
- [ ] **OP-1** (M, M2) Load test against NFR-1.
