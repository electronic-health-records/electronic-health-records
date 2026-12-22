# Lessons from Ruben Talstra's crates

Read on 2026-12-22 from <https://crates.io/users/rubentalstra> (60 crates, all pages, through the crates.io API) and
shallow clones of the repositories they name. Most belong to the FerroHEALTH organisation, which has its own page:
[FerroHEALTH](../ferrohealth/index.md). This page is the author's crate list and the few that are not FerroHEALTH's.

**Nothing was built or run, no code was copied, and most crates' source was not read.** Download counts and badges are
the registry's and the author's own; who uses any of it was not established. This is not legal advice.

## Advice

1. **Take ideas, never code.** Most repositories are Business Source License 1.1 (Licensor Cadasto B.V.): production
   use only for non-commercial purposes, with no hosted or embedded service and no sale for a fee; each version
   becomes Apache-2.0 four years after publication. Several library crates declare MIT OR Apache-2.0 in their own
   `Cargo.toml` (`ihe-atna`, `ehds-logging`, `eehrxf`, `ferrobridge-hl7v2`, `ferrobridge-term`, `ihe-iti`), which
   was read; a dependency on one is a separate decision, with its whole dependency tree checked, and none is proposed.
2. **Young and fast-moving.** Versions are pre-1.0 and change often (`ehds-logging` 0.50.0, `hl7v2-types` 0.1.130),
   and the clones were shallow, so history and support could not be judged.
3. **The useful part is the checks they make.** Those are in [FerroHEALTH](../ferrohealth/index.md) (tasks FH) and
   [EHDS](../../ehds/index.md) (tasks EHDS).

## The crates, by family

| Family | Crates | Note for this project |
|---|---|---|
| Server plumbing | `ferrohealth-secret`, `-config`, `-server`, `-telemetry`, `-health`, `-perf`, `-openpgp-pq`, `-usage-report` | Ideas: unknown settings refused (FH-1), idle-cost gate (FH-8). Usage reporting to a vendor: do not adopt |
| Sign-in and access | `ferrohealth-smart`, `-authz`, `-session` | BUSL-1.1. Input to IO-2 (FH-9) |
| Audit and EHDS logging | `ihe-atna`, `ehds-logging` | [EHDS](../../ehds/index.md) |
| Exchange and FHIR | `eehrxf`, `fhir-types`, `fhir-search`, `ferrobridge-*`, `fhirconnect`, `hl7v2-types`, `nl-generic-functions`, `omop-cdm`, `omocl` | Watch `eehrxf` when the exchange format is adopted (NA-13) |
| Identity | `ihe-iti` | [Matching compared](../ferrohealth/index.md#patient-matching-compared) |
| openEHR | `openehr-*`, `openehr-mapping-core`, `openehr-federation` | No new advice: see [openEHR](../openehr-rust/index.md) |
| Terminology | `concept-graph`, `concept-store`, `designation-index`, `classification`, `rf2`, `sct-scg`, `sct-ecl`, `loinc`, `rxnorm-rrf`, `icd11`, `labcodeset`, `dhd-thesaurus`, `gstandaard`, `fhir-terminology`, `ferrobridge-term` | An adapter to any FHIR terminology server (FH-7) beats bundling one |
| Console UI | `ferrohealth-ui` | Not applicable: our UI is Svelte with Lily |

## Not FerroHEALTH's

| Crate | Licence read | What it is | Use here |
|---|---|---|---|
| `veredictum` | Apache-2.0 | A conformance instrument for openEHR data repositories: a catalogue of checks run from outside | The shape only (a published catalogue of conformance cases, run against a live server, for OM-14). It cannot test a FHIR API |
| `xportrs` | MIT | SAS XPT files, for regulatory submissions | None |
| `mdbook-termlink` | MIT | Links glossary terms in mdBook output | None |
| `cc-shift` | Apache-2.0 | Switches a coding assistant between accounts | None |
