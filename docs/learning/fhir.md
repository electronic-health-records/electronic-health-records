# Learning FHIR R4 with this project

A path for a developer who has not used FHIR, using this repository's own server as the thing to try things on.
It takes about three hours. **Not for clinical use.** Every exercise uses made-up people on your own machine.

FHIR (Fast Healthcare Interoperability Resources) is HL7's standard for exchanging health records over HTTP: records
are **resources** (`Patient`, `Observation`, `AllergyIntolerance`) in JSON, read and written with ordinary REST
calls, with codes from shared terminologies. This project serves a small part of FHIR R4 (4.0.1) beside its own
`/api`; [interoperability](../../spec/interoperability/index.md) says what and why.

## 1. Read (about one hour)

From the FHIR R4 specification at hl7.org, in this order:

1. [Overview for developers](https://hl7.org/fhir/R4/overview-dev.html): resources, references, the REST interface.
2. [Resource](https://hl7.org/fhir/R4/resource.html), the parts every resource has: `id`, `meta.versionId`.
3. [Patient](https://hl7.org/fhir/R4/patient.html): read the elements table, and note which ones this server stores (step 6 of the tutorial).
4. [RESTful API](https://hl7.org/fhir/R4/http.html): read, search, create, update, and "Managing Resource Contention" (`ETag`, `If-Match`).
5. [Search](https://hl7.org/fhir/R4/search.html): parameters, the `searchset` `Bundle`, and "Handling Errors", where a server may ignore a parameter it does not know. This one refuses instead.
6. [Bundle](https://hl7.org/fhir/R4/bundle.html) and [OperationOutcome](https://hl7.org/fhir/R4/operationoutcome.html).
7. [Terminologies](https://hl7.org/fhir/R4/terminologies.html): code systems, value sets and why a code has a `system`; then [Observation](https://hl7.org/fhir/R4/observation.html) and the [vital signs profile](https://hl7.org/fhir/R4/observation-vitalsigns.html) (LOINC codes, UCUM units).

R4 is used here because it is what most systems in service exchange; R5 is newer. Which version a country uses is
set by its national guides (UK Core and US Core are both R4), not by this project.

## 2. Do (about 30 minutes)

Start the stack with [tutorial 2](../tutorials/02-run-the-record/index.md), then work through
[tutorial 8: the record as FHIR](../tutorials/08-the-record-as-fhir/index.md). It covers the `CapabilityStatement`, a
search and a read, a refused filter, an empty list that is not "none", codes and units, a versioned change, and FHIR
going through the same access checks as the rest of the API.

## 3. Exercises (about one hour)

Each has an answer to check against: the server, or the code named.

1. **Search by identifier.** Find Ada Alder by her number, not her name. FHIR writes a token search as
   `identifier=<system>|<value>`. *Check:* the same one entry as tutorial 8 step 2; and `identifier=9991000003`
   without the system: what does this server do, and why might a number with no system be dangerous to match on?
2. **A birth date.** Search `birthdate=1930-01-01`, then `birthdate=ge1930-01-01`. *Check:* the second is refused.
   Read `search_from` in `electronic-patient-record-service-with-rust/src/controllers/fhir.rs` for the reason.
3. **Paging.** Search `family=Sandbox` with `_count=2`. Follow `Bundle.link` with `relation` `next` until
   there is none. *Check:* does a page that may be followed carry `total`? The comment above `bundle` in the same
   file says why not.
4. **Missing is not absent.** Find a sandbox patient with no vital signs and read `Observation?patient=`.
   *Check:* the warning entry, and why a receiver must not show "normal" (the [domain model](../../spec/05-domain-model.md): "absent is not zero"; and the
   project rule in `AGENTS.md`: absent evidence is `null` with a reason, never zero).
5. **Read the conformance gap.** Pick one element of [Patient](https://hl7.org/fhir/R4/patient.html) this server
   refuses (step 6 showed `maritalStatus`). Find where the refusal is made (`patient_from` in `fhir.rs`, from the list of dropped elements that
   `interop/fhir_patient.rs` returns) and the tests that hold it (search both files for `maritalStatus`). *Check:* change the test's element and watch it fail.
6. **Validate a resource.** Save one `Patient` from step 2 to a file and run the HL7 FHIR validator on it
   (`scripts/gates/fhir-validator.sh` shows how this project runs it). *Check:* what it says about profiles; this
   project claims none.

## 4. Where to go next

- The mapping code: `electronic-patient-record-service-with-rust/src/interop/` (`fhir_patient`, `fhir_allergy`, `fhir_observation`).
- The FHIR routes and their rules: the "FHIR" rows of the [service spec](../../electronic-patient-record-service-with-rust/spec/index.md).
- A national guide: [UK Core](https://simplifier.net/hl7fhirukcorer4) or [US Core](https://hl7.org/fhir/us/core/). Neither is implemented here.
- [SMART on FHIR](https://hl7.org/fhir/smart-app-launch/), how apps get tokens for FHIR servers. Not implemented here.
- [Rust patterns for clinical software](rust-healthcare.md), the rules the code behind these answers keeps.

## Not done, not verified

Written 2026-12-13. The reading list was chosen by the author, not by a FHIR teacher, and the times are guesses. The
exercises were not tried by a newcomer, and exercise 6 was not run while this page was written. Tutorial 8 was run as written
(see its page). The links to hl7.org, loinc.org, simplifier.net and the US Core guide were not followed while writing.
