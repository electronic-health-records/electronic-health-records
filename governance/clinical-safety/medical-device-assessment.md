# Medical device qualification: feature by feature (UR-5, DRAFT for the manufacturer)

**Not legal or regulatory advice, not signed, and NOT FOR CLINICAL USE.** Written by an AI coding assistant on
2026-12-30 for whoever takes the part of the manufacturer (OQ-UR1) and signs [the intended use](intended-use.md) (UR-1,
OQ-UR2). No regulatory adviser, Clinical Safety Officer or lawyer has read it. **Every manufacturer decision column is
left blank on purpose:** only the manufacturer, against its signed intended use, can decide whether a feature is a
medical device, is not a medical device, or is left out of a release (OQ-6).

## Source and limits

- **Framework:** UK Medical Devices Regulations 2002 (SI 2002/618, as amended) and the MHRA's guidance
  [*Medical devices: software applications (apps)*](https://www.gov.uk/government/publications/medical-devices-software-applications-apps)
  (*Medical device stand-alone software including apps (including IVDMDs)*, including its guidance on Electronic Patient
  Records, decision support, and clinical calculators).
- **Reading limit:** the MHRA guidance PDF itself could not be downloaded directly from `gov.uk` in this environment;
  the questions below were compiled from published summaries and excerpts of the MHRA guidance and MEDDEV 2.1/6.
  Before relying on this table, the manufacturer must read the current published MHRA guidance in full and check any
  reforms to UK MDR 2002 in force at the date of assessment.

## The MHRA qualification questions

The MHRA guidance evaluates stand-alone software step by step, together with specific boundary rules for Electronic
Patient Records (EPRs), decision support, and clinical calculators:

1. **Step 1 — Software:** Is the product software?
2. **Step 2 — Stand-alone:** Is it stand-alone software (not incorporated into a hardware medical device)?
3. **Step 3 — Action on data:** Does it perform an action on data beyond storage, archival, communication, simple
   search, or lossless compression?
4. **Step 4 — Individual patient benefit:** Is the action for the benefit of individual patients (as opposed to
   population-level statistics or purely administrative tracking)?
5. **Step 5 — Medical purpose:** Does the manufacturer's intended purpose fall within the statutory definition of a
   medical device (diagnosis, prevention, monitoring, treatment, or alleviation of disease, injury, or handicap)?
6. **EPR, decision support, and calculator boundary factors:**
   - **EPR baseline:** An EPR that simply replaces a patient's paper file (storing, retrieving, displaying clinician
     entries) is generally not a medical device.
   - **Automated reasoning:** Decision support that applies automated reasoning (a calculation, rule, or algorithm) to
     patient data is usually a medical device when intended for a medical purpose.
   - **Verification and EPR extraction:** Simple scores or basic arithmetic that the intended user can easily verify by
     hand are less likely to qualify; calculations that automatically pull fields from an EPR, use multi-variable logic
     or hidden/linked lookup tables, or cannot be easily verified by the user are more likely to qualify.
   - **Drug or device linking:** Any calculator or decision support tied to specific medicinal dosing or a hardware
     medical device generally qualifies regardless of mathematical simplicity.

## Feature-by-feature worksheet

Each row matches the features listed in [the UK roadmap](../../spec/adoption/uk-roadmap.md#is-any-of-it-a-medical-device)
plus the core record baseline. **Facts** describe what the code in this repository actually does on 2026-12-30;
**Manufacturer's verdict** and **Basis / action** are left blank for the manufacturer.

| Feature | State today | Facts (what the software does, inputs, outputs, verifiability) | MHRA questions to answer against signed intended use | Manufacturer's verdict (`Device` / `Not a device` / `Excluded`) | Basis / action (class, conformity route, or removal) |
|---|---|---|---|---|---|
| **Core electronic health record** (store, read, search, audit, FHIR/HL7 exchange of identity, allergies, problems, notes, referrals, refusals, adjustments, deaths) | On | Stores append-only clinician-entered records, enforces access control and masking, shows entries as recorded (with timestamps and authors), and exchanges them via REST, FHIR R4/R5, and HL7 v2. Performs storage, retrieval, search, formatting, and communication without automated diagnostic or therapeutic reasoning. | **Steps 1–2:** Software, stand-alone. **Step 3:** Does any view, summary state (`not-recorded` / `active`), or banner rendering go beyond storage, simple search, and display? **Steps 4–5:** Does the signed intended use keep the core record strictly as a paper-file replacement? | | |
| **Average of blood pressures** (`GET /api/patients/{id}/observations/average`, `OM-10`) | **Off** by default (`EHR_CALCULATORS` must enable it) | Pulls systolic and diastolic vital-sign observations stored in the EPR over a caller-chosen period, excludes entered-in-error and incomplete rows, computes the arithmetic mean (`f64`), and returns count, mean, and period. Displays no diagnostic threshold, category, or treatment recommendation. | **Steps 1–2:** Software, stand-alone. **Step 3:** Action on data beyond storage (arithmetic mean over stored EPR rows). **Step 4:** Individual patient. **Step 5 & calculator boundary:** Is the mean intended for a medical purpose (e.g., hypertension diagnosis/monitoring)? Because it extracts rows directly from the EPR, can a clinician easily verify which readings were included and the arithmetic? Should it remain off / excluded unless UKCA/CE-marked? | | |
| **Vital signs marked high or low** (`observations_store.rs`, `VitalsSection.svelte`) | On | Compares a recorded numeric vital sign against a reference range supplied by the sender (`range.low` / `range.high` on the entry itself; no built-in clinical normal ranges are stored or chosen by the software) and flags values outside that supplied range. Preserves exact recorded decimals (`EH-25`). | **Steps 1–2:** Software, stand-alone. **Step 3:** Compares two stored values and derives a high/low flag. **Step 4:** Individual patient. **Step 5 & boundary:** Does displaying a high/low comparison against a sender-supplied range constitute automated reasoning for monitoring/diagnosis, or easily verifiable display of recorded reference bounds? Does it trigger any alarm or clinical action (today: no)? | | |
| **Vaccinations due** (`GET /api/patients/{id}/vaccinations/schedule`, `vaccination-safety` crate, `VaccinationsSection.svelte`) | On (when a country pack is enabled; UK schedule built in, unreviewed) | Pulls the patient's birth date, death assertions, and recorded vaccination history from the EPR, evaluates them against a bundled multi-rule schedule lookup table (age windows, minimum intervals, dose counts, contraindication screening questions), and outputs per-disease standing (`due`, `overdue`, `complete`, `not-yet`, `unknown`, `not-covered`) and due dates. Marks `reviewed_by: null` and states due never means safe. | **Steps 1–2:** Software, stand-alone. **Step 3:** Multi-variable rule evaluation over EPR fields and an internal schedule table. **Step 4:** Individual patient. **Step 5 & boundary:** Prevention of disease (immunisation scheduling) is a statutory medical purpose; it pulls EPR data and uses linked lookup tables that cannot be trivially verified at a glance, and relates to vaccine administration (medicinal products). Strong candidate for medical device qualification if included in a clinical release. | | |
| **Malnutrition criteria (GLIM)** (`GET /api/patients/{id}/nutrition-assessments/criteria`, `nutrition-safety` crate, `NutritionSection.svelte`) | On (unreviewed) | Pulls each recorded nutrition assessment and the patient's birth date from the EPR, computes BMI (`kg/m²`) and percentage weight loss over elapsed days, applies bundled GLIM phenotypic and etiologic threshold tables (age- and reference-group-dependent), and outputs `outcome` (`met`, `not-met`, `unknown`, `not-covered`) and `stage` (`moderate`, `at-least-moderate`, `severe`). Marks `reviewed_by: null` and states it is not a diagnosis. | **Steps 1–2:** Software, stand-alone. **Step 3:** Intermediate/complex calculation (BMI, percentage weight change, date arithmetic) plus multi-variable threshold lookup tables on EPR fields. **Step 4:** Individual patient. **Step 5 & boundary:** Assessing and staging malnutrition bears directly on diagnosis and treatment; disclaimer ("not a diagnosis") does not override functional behaviour under MHRA guidance. Strong candidate for medical device qualification if included in a clinical release. | | |
| **Fluid balance** (`GET /api/patients/{id}/fluid-entries/balance`, `FluidSection.svelte`) | On (API and UI screen) | Pulls fluid intake and output entries from the EPR over a caller-chosen `[from, to]` window, sums intake and output (`f64` mL), subtracts output from intake (`balance_ml`), counts estimated/unmeasured/boundary-crossing entries, and marks `state` (`partial`, `as-recorded`, `not-recorded`). Holds no fluid target, alert, or dosing recommendation. | **Steps 1–2:** Software, stand-alone. **Step 3:** Sums and subtracts EPR records filtered by timestamp window. **Step 4:** Individual patient. **Step 5 & boundary:** Arithmetic is simple addition/subtraction, but it extracts multiple timestamped rows automatically from the EPR (including cross-boundary rules) and is used clinically to guide fluid therapy/monitoring. Can the intended user easily verify all included rows and totals? | | |
| **Duplicate check at registration** (`electronic-health-record-matcher`, `POST /api/patients/compare`, registration screen) | On | Computes weighted string/date/identifier similarity scores between candidate demographic records (names, transliteration, Soundex, nicknames, cross-language name forms, birth date, sex, death date, postcode, telecom, national health number) and returns `AutoLink` (only with shared verified identifier and passing guards), `Review`, or `NonMatch` with explanations. Registration never auto-merges; it shows possible duplicates to a person. | **Steps 1–2:** Software, stand-alone. **Step 3:** Algorithmic scoring and classification on patient identity data. **Step 4:** Individual patient records (wrong merge causes clinical harm: `H-001`, `H-002`, `H-020`). **Step 5 & boundary:** Is patient identity matching an administrative/record-integrity function outside UK MDR 2002 (managed under DCB0129/DCB0160 clinical safety), or does it have a medical purpose? | | |
| **Separate clinical modules** (`modules/clinical-decision-support` NEWS2 & CDS Hooks, `modules/intensive-care-unit` SOFA/CAM-ICU, and 44 of the 46 specialty rule libraries) | **Separate** (the record does not import or call them; only `vaccination-safety` and `nutrition-safety` are linked into the record service) | Pure-Rust scoring/rule libraries and standalone services (NEWS2 early warning scores, SOFA organ failure scores, CAM-ICU delirium assessment, CDS Hooks rules, and specialty clinical rule libraries across laboratory, pharmacy, ED, ICU, oncology, maternity, etc.). None is wired into `electronic-health-record-service-with-rust`. | **Steps 1–5 & boundary:** Each scoring engine / CDS rule library performs automated clinical reasoning on individual patient data for diagnosis, monitoring, triage, or treatment. Must be kept excluded from any non-device EPR release, or individually qualified, classified, and conformity-assessed as SaMD before integration. | | |

## Decisions left for the manufacturer

1. Confirm the signed [intended use](intended-use.md) (`OQ-UR2`) before filling in any verdict above.
2. Check every question against the current full MHRA guidance PDF and any UK MDR 2002 amendments in force.
3. For every feature marked **Device**, decide whether to remove/disable it from the first release (`OQ-6`) or take it
   through UKCA / CE conformity assessment (including classification, QMS, clinical evaluation, and MHRA registration).
4. For every feature marked **Not a device**, record the written rationale in the clinical safety file alongside
   DCB0129 hazard controls (`H-001`–`H-111`).
