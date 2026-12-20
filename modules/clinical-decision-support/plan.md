# Plan: Clinical Decision Support

Research date: 2026-12-20. Evidence, stated plainly: web pages and the source repository, read in one sitting by a model. Facts
marked **[uncertain]** came from a search summary or a secondary source and must be checked before anything depends on them.

## 1. Goal

A CDS Hooks service whose messages can be checked, which says when it does not know, and which can show that its messages
are worth their interruption.

## 2. What electronic-health-records taught

Read at commit `2e03b90cc`. It is a monorepo of a pure Rust matcher, an Axum service, a SvelteKit UI and two mobile scaffolds.

| Taken | Why |
|---|---|
| Pure, explainable library at the core | The matcher's "absent evidence is `None` with a note" is exactly what decision support needs |
| Specification, code and test in one commit; numbered chapters | One way to read both projects |
| Hazard log whose evidence names tests, checked in CI | The script is reused unchanged |
| Version by header; refusals that name a field and never a value | Same API conventions |
| Pinned toolchain, checked-arithmetic lints, gate scripts shared by CI and the desk | Same quality bar |

| Left out | Why |
|---|---|
| PostgreSQL, Keycloak, containers | Nothing is stored or deployed yet |
| Mobile apps, 52 locales, `llms.txt`, load harness | Nothing to carry yet |

Its plan (§4, §7.2) says: use CDS Hooks for decision support, and do not build a drug knowledge base. Its client (OR-5, OE-6)
is not built, so the two have not been tried together.

## 3. Standards

| Choice | Finding |
|---|---|
| CDS Hooks 2.0.1 | The current published version. Version 3.0.0 is in ballot **[uncertain]** |
| `patient-view` (maturity 5), `order-sign` (5), `order-select` (4) | The three hooks the record plans to call. The first two are built |
| Prefetch only | Avoids holding an access token. A service may answer 412 when it lacks data |
| FHIR R4 vital signs codes | LOINC and UCUM fixed by the profile. None there for ACVPU or air and oxygen |

## 4. Evidence

- Drug alerts in order entry were overridden 46.2 to 96.2 percent of the time across 23 studies (Poly and others, 2020)
  **[uncertain: read through a search summary]**. So: exact matches only, override reasons on every loud card, and feedback
  from the first version.
- NEWS2 was chosen first because its source is public, numeric and free to reproduce on conditions, and the RCP states whom
  it must not be used for.
- The RCP recommends observations at least every 12 hours for a score of 0 (executive summary, recommendation 38). So a
  reading older than that is not used.

## 5. Landscape

| Project | Note |
|---|---|
| CQF Ruler and HAPI FHIR Clinical Reasoning (Java, Apache-2.0) | CQL, CDS Hooks and an artefact store. Ruler is moving into HAPI **[uncertain]**. A test oracle if we take CQL |
| OpenCDS | Not researched |
| Commercial drug knowledge | Licensed. Integrate, never copy |

## 6. Regulation

The FDA's guidance was reissued in January 2026 and HTI-5 was finalized in October 2026 **[uncertain on its content]**. Neither was
read in full. A device assessment comes before any clinical use (OQ-2).

## 7. Risks

| Risk | Answer |
|---|---|
| Wrong or missing message harms someone | Hazard log; not for clinical use; OQ-1 |
| Silence is read as reassurance | Stated in `usageRequirements` and in hazards H-002 and H-005; not solved |
| Too many messages | Feedback now, analytics next (AN-1) |
| A source changes | Versioned knowledge; change control |
| One maintainer, no clinician | Said on every page |
