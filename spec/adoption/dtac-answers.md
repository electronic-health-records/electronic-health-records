# DTAC answers: the project's half (NA-10, draft)

Draft answers to the **Digital Technology Assessment Criteria for Health and Social Care (DTAC), form version 2.0, last
updated 24 February 2026**, required in place of version 1.0 from 6 April 2026. **Not for clinical use. Not a submission.**
Nothing here has been reviewed by the maintainer, a Clinical Safety Officer, a data protection officer or an assessor.

**Source.** The form was read from `dtac_form_2.0_february_2026.docx` (77,476 bytes, SHA-256
`fc8b64305d5b536ad1f9cafd7fd602ce9703adffaeceb5d9bdff46d25224ad60`) on 2026-12-13. It was fetched through
`nhsd-proxy.openprescribing.net`, a third-party copy of NHS Digital's site, because `digital.nhs.uk` refused the
request (403) and `transform.england.nhs.uk` did not resolve from here. Check the copy against NHS England's own before
any use. The form says to download it at the point of use.

**Who fills it in.** DTAC is completed by the *manufacturer* of a digital health technology, or by the seller with the
manufacturer. This repository is open-source software that nobody places on the market as it stands; whoever adapts it
and puts it into service in England would be the manufacturer for DTAC, DCB0129 and the medical-device boundary.
Whether that stays so is OQ-UR1 ([the UK roadmap](uk-roadmap.md)). So every answer here is **what the software can support**, for that organisation to adopt, change or refuse.

**Rule.** No answer is "Yes" without a file in this repository behind it. "Theirs" marks a question only the
manufacturer or the deploying organisation can answer.

## A. Company information (not assessed)

A1 to A12 (company, product, contacts, registration, CQC): **theirs.** The product name and version would be the
release they ship (this repository's service is 0.2.0, a scaffold).

## B. Value proposition (not assessed)

| Code | Draft | Evidence |
| --- | --- | --- |
| B1 | Patient Care or Support (an electronic health record) | [purpose](../01-purpose-and-vision.md) |
| B2 | An electronic health record for clinicians and patients: identity and matching, consent, care relationships, allergies, vital signs, results, referrals, an audit trail, a FHIR R4 and HL7 v2 interface. **A scaffold (milestone M0); not for clinical use.** | [implementation status](../14-implementation-status.md) |
| B3 | Intended users: clinicians, clinical administrators, auditors, patients and proxies. **No benefit has been validated**: no evaluation, trial or study | [stakeholders](../03-stakeholders-and-users.md), [draft intended use, unsigned](../../governance/clinical-safety/intended-use.md) |
| B4 | The data flows are drawn in the data-flow page; a user journey for a site is theirs | [data flow](../../governance/data-flow.md) |

## C1. Clinical safety (assessed)

| Code | Draft | Evidence |
| --- | --- | --- |
| C1.1.1, C1.1.2 | **Theirs.** Whether a release is software as a medical device depends on its intended purpose as marketed. Some planned functions (decision support, early-warning scores) would need the MHRA boundary assessed. No intended purpose is signed | [compliance](../12-compliance.md), [draft intended use](../../governance/clinical-safety/intended-use.md), [draft medical device worksheet](../../governance/clinical-safety/medical-device-assessment.md) |
| C1.2 | **Yes**: it is designed to support direct care | [purpose](../01-purpose-and-vision.md) |
| C1.2.1 | Not applicable (in scope of DCB0129) | |
| C1.2.2 | **No.** Clinical risk management is drafted, not done to DCB0129: no Clinical Safety Officer is appointed, and nothing is signed | [risk management plan](../../governance/clinical-safety/risk-management-plan.md) |
| C1.2.3 | Not provided as a complete system. A draft plan exists | the same |
| C1.2.4 | **Not provided.** A hazard log is kept (every hazard "controlled-unreviewed" at best; none accepted or closed); a safety case report is a template only | [hazard log](../../governance/clinical-safety/hazard-log.csv), [safety case template](../../governance/clinical-safety/safety-case-report-template.md) |
| C1.2.5 | **Theirs.** The project names no CSO; a deploying site names its own (OQ-2) | [open questions](../16-open-questions.md) |

## C2. Data protection (assessed)

| Code | Draft | Evidence |
| --- | --- | --- |
| C2.1 | **Theirs** (the DSPT is per organisation) | |
| C2.2 | Yes: it processes personal and special-category data, and data about the dead (reports of a death) | [personal data inventory](../../governance/personal-data-inventory.csv) |
| C2.2.1 | **Theirs** (ICO registration) | |
| C2.2.2 | A DPIA **draft** exists for the deployer to complete; not provided as theirs | [DPIA](../../governance/dpia.md) |
| C2.2.3 | **Theirs.** The UI has a privacy page about what the browser keeps; a transparency notice for patients is not written | UI `/privacy` |
| C2.2.4 | The licence is in the repository; terms of use for users are theirs | [licence](../../LICENSE.md) |
| C2.2.5, C2.2.6 | **Theirs**: the software has no hosted service; where data is stored is where they run it | [record of processing](../../governance/record-of-processing.md) |

## C3. Technical security (assessed)

| Code | Draft | Evidence |
| --- | --- | --- |
| C3.1 | **Theirs** (Cyber Essentials certifies an organisation) | |
| C3.2 | **Theirs** | |
| C3.3 | **Not provided.** No external penetration test has been done | [security policy](../../docs/security/policy.md), [NIS2 answers](nis2-supplier-answers.md) |
| C3.4 | **Unable to confirm.** Practices that match parts of the code are in place (a security policy, dependency checks with a waiting period, a review checklist, an ASVS reading, signed commits), but the project has not assessed itself against the DSIT/NCSC Software Security Code of Practice | [security](../../docs/security/index.md) |
| C3.5 | A plan exists: multi-factor authentication is the identity provider's (Keycloak or another OIDC provider). The service cannot yet tell a second factor from a password (it reads no `acr` or `amr`) | [MFA plan](../../governance/mfa-plan.md) |
| C3.5.1 | **Theirs** (supplier support access) | |
| C3.6 | **Yes**: logging and audit are defined: an append-only, hash-chained audit trail of reads and writes (that every access is covered is not verified); JSON log lines with a request id and no patient values; metrics and alert rules | [audit](../audit/index.md), service spec "Request id in the audit trail", [monitoring](../../operations/monitoring/README.md) |

## C4. Interoperability (assessed)

| Code | Draft | Evidence |
| --- | --- | --- |
| C4.1 | **Yes** | [API surface](../09-api-surface.md) |
| C4.1.1 | FHIR R4 (`Patient`, `AllergyIntolerance`, `Observation`, `Flag`, `Device`, `AuditEvent`; resources checked by the HL7 FHIR validator in CI), HL7 v2 ADT over MLLP for registration feeds, and a REST API with an OpenAPI document. FHIR R4 because UK Core is written for it. **Not** conformant to UK Core, which is not implemented | [interoperability](../interoperability/index.md), [ADR 0003](../adrs/0003-fhir-r4.md) |
| C4.1.2 | **Cannot confirm** either part: the API has not been checked against the GDS API technical and data standards or the NHS England guidance | |
| C4.1.3 | The OpenAPI document is in the repository and generated from the code; the FHIR CapabilityStatement is at `/fhir/R4/metadata`; tutorials show the calls | [openapi.json](../../electronic-health-record-service-with-rust/openapi.json), [tutorial 8](../../docs/tutorials/08-the-record-as-fhir/index.md) |
| C4.2 | Yes | |
| C4.2.1 | **Yes**: NHS numbers are stored as identifiers and validated (modulus 11; placeholders such as ten repeated digits refused) | [national number](../../electronic-health-record-matcher-with-rust/src/national_number.rs) |
| C4.2.2 | **No.** There is no connection to the Personal Demographics Service | |
| C4.2.3 | Weighted matching on several fields, with a valid national number as a key; a missing field never counts as agreement; a possible duplicate goes to a person, never to an automatic link; every field's contribution is explained | [patient identity](../patient-identity/index.md), [ADR 0006](../adrs/0006-matcher-as-a-separate-crate.md) |
| C4.2.4 | **No**: patients sign in through the deployment's identity provider (Keycloak in development), not NHS login | [ADR 0010](../adrs/0010-keycloak-for-staff-sign-in.md) |
| C4.2.5 | Not applicable as built (no public-health or adult social care use is designed) | |
| C4.2.6 | OIDC through the deployer's identity provider; the browser holds no token; every read and write is checked by the policy engine and audited | [ADR 0009](../adrs/0009-backend-for-frontend.md), [access control](../access-control/index.md) |

## D1. Usability and accessibility (scored)

| Code | Draft | Evidence |
| --- | --- | --- |
| D1.1 | Not provided: no site's care pathway exists. Tutorials show the screens and calls | [tutorials](../../docs/tutorials/index.md) |
| D1.2 | **No.** No testing with intended users has been done | |
| D1.3 | **Cannot confirm** as read for this form; the Accessible Information Standard (DAPB1605) is cited in the design for communication needs, not assessed against | [reasonable adjustments](../reasonable-adjustments/index.md) |
| D1.4 | Yes (web; two mobile app scaffolds) | |
| D1.4.1 | **No.** Automated axe checks at WCAG 2.2 AA pass on each page in the browser tests, but no audit has been done and no disabled person has tested it; automated checks find only some faults | UI spec "Accessibility"; [EN 301 549](en-301-549.md) |
| D1.4.2 | **Theirs** (a timescale needs an audit and a plan) | |
| D1.4.3 | None: the UI's accessibility page says it is not an accessibility statement | UI `/accessibility` |
| D1.5 | **None**: no service has run for twelve months | |

## Not done, not verified

Written 2026-12-13 from the form's text and this repository. The form's guidance column was read only where quoted
above. The NHS England copy of the form was not compared with the third-party copy. No answer has been checked by an
assessor, and the "Theirs" answers need an organisation that does not exist yet.
