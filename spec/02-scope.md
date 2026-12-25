## 2. Scope

**In scope for 1.0** (ambulatory first, inpatient core next): patient identity and registration; summary and banner;
problems, allergies, medications, immunisations, histories, vitals and flowsheets; encounters and basic ADT; notes,
templates and structured forms; orders and results with closed-loop follow-up; prescribing with interaction checks via
an external CDS service; care pathways and plans, teams, tasks, referrals (the pathway is the organising unit, [5.2.1](05-domain-model.md)); scheduling; patient portal; audit, consent,
break-the-glass; FHIR R4 API, SMART App Launch, CDS Hooks client, HL7 v2 inbound.

**Reach.** The product is for use worldwide, by countries, regions and federations (a national health service, a state or
province, a supranational body such as the European Union, a federation of providers).

**Equity rule.** For every standard, protocol, convention or locale the product handles, the capability for one
jurisdiction is not richer than for another by accident of where the project began. In practice: (1) the **core model is
neutral** and carries no country's assumption (name order, a single family name, a national identifier, a date or number
format, a calendar, a currency, a unit system, a first day of the week, a week of rest, a right-to-left script, a postal address shape);
(2) a country's rules live in a **pack** that a deployment selects (FHIR profiles, terminologies, identifier systems,
messaging such as HL7 v2 variants or national formats, consent and privacy rules, regulatory text, locale data); (3) the
**same evidence** is asked of every pack (a validator or test passes, a local reviewer, an honest claim), and an unverified
pack says so; (4) when two jurisdictions conflict, neither wins silently: the deployment's configuration decides and the
record keeps the rule that applied; (5) a gap is **named**, with the country it affects, never left as an unlisted default.
Today the repository is weighted to the UK and US (UK Core, US Core, UK health service and HIPAA text, SNOMED CT UK, English strings);
that is a known imbalance (task IO-19), not a design choice.

 1.0 ships the base FHIR R4 API plus the UK Core and US Core packs, because
those are the ones this project can test today; every other country, and every other kind of standard, is added as a pack (IO-18, IO-19) and is not claimed until
its pack validates. Regulatory text that names one country (for example UK MDR 2002 below, DCB0129, HIPAA) is that
country's rule, not a universal one; a deployer in another country applies their own.

**Out of scope for 1.0**: billing and claims (X12, England's PbR); a licensed drug knowledge base (we integrate one);
e-prescribing network certification (Surescripts, EPS) and EPCS; PACS (link via ImagingStudy/DICOMweb); LIS/RIS
internals; eMAR with barcode scanning (planned M7, EM-2; see the [module map](19-module-map.md)); ONC certification itself; eCQM/QRDA; public-health eCR;
offline-first data entry; emergency department triage (Manchester Triage System or another), decided post-1.0 on
2026-10-23 (OQ-T2). The data model stays compatible: triage would be append-only assessments on an Encounter. The
design takes a pluggable, versioned triage pack so that more than one system can be loaded, and only one is planned
(OQ-T4). No triage content is in the repository until its licence is settled (OQ-T1).

**Boundary with electronic-patient-record.** `electronic-patient-record`, this project's earlier name, is kept as a separate
project with its own repositories, site and published crates; it is not renamed, transferred or deleted by this one
([ADR 0015](adrs/0015-electronic-patient-record-is-a-separate-project.md)).

**A standalone billing library (2026-12-20).** [`modules/revenue-cycle-management-service/revenue-cycle-management`](../modules/revenue-cycle-management-service/revenue-cycle-management/spec/index.md) is a
separate published crate for charges, claims, payments and receivables. It does not bring billing into the 1.0 scope: the
service does not depend on it and the record stores no price, balance or card data (PP-8). It has a
[service](../modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/spec/index.md) and a [UI](../modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/spec/index.md) of its own, both stateless and
without sign-in, which the record does not call. Whether a port ever joins them is
OQ-PP4.

**A standalone clinical decision support module (2026-12-20).** [`modules/clinical-decision-support`](../modules/clinical-decision-support/spec/index.md) is
a CDS Hooks 2.0 service with its own libraries, UI and hazard log. It does not bring decision support into the 1.0 scope: the
record does not call it, it has no sign-in, and no clinician has reviewed it.

**A standalone intensive care unit module (2026-12-21).** [`modules/intensive-care-unit`](../modules/intensive-care-unit/spec/index.md) starts the intensive care capabilities with the parts that are pure rules (SOFA, CAM-ICU with RASS, the ICU Liberation bundle, the rule that a raw device reading is never charted), with its own hazard log. A stateless service and a UI over those rules are built; flowsheet storage and screens, device integration, titration and alerts are not; the record does not call it (ICU-OQ-4); no clinician has reviewed it.

**Eight more standalone modules of pure rules (2026-12-21).** Laboratory, pharmacy, emergency department, operating theatre, maternity and neonatal, paediatrics, task management and patient flow each start with the parts that are pure rules, as libraries with their own hazard logs: [laboratory](../modules/laboratory/spec/index.md), [pharmacy](../modules/pharmacy/spec/index.md), [emergency department](../modules/emergency-department/spec/index.md), [operating theatre](../modules/operating-theatre/spec/index.md), [maternity and neonatal](../modules/maternity-neonatal/spec/index.md) and [paediatrics](../modules/paediatrics/spec/index.md), [task management and handover](../modules/task-management/spec/index.md) and [patient flow](../modules/patient-flow/spec/index.md). No clinical content is built in: every range, interaction, threshold, checklist item and chart is data a caller supplies with its source, and the tests use invented numbers. No service, UI or storage; no clinician has reviewed them; the record does not call them.

**Two more modules of pure rules (2026-12-24).** [Vaccinations](../modules/vaccinations/spec/index.md) (the next dose of a course, the questions before a dose, whether a vial may be used, and tracing a withdrawn batch) and [nutrition](../modules/nutrition/spec/index.md) (a screening score, weight change, food against a diet order, intake against a target, and the check of a feeding tube), on the same terms as the eight above, but that each holds published content, copied from documents that it names and reviewed by no clinician: the UK's routine childhood schedule, and the GLIM criteria for malnutrition. No service, UI or storage of their own. The record uses the vaccinations module: it keeps vaccinations (FR-3.2, RC-5), and works out where a person stands in the schedule when a country pack names one. It uses the nutrition module as well: it keeps nutrition assessments (EM-3, in part), and says what the criteria say of each. It uses none of that module's rules for screening, diet orders, intake or feeding tubes.

**Eleven specialty modules of pure rules (2026-12-24).** [Oncology](../modules/oncology/spec/index.md) (whether a cycle of treatment may start, and a lifetime dose); [Histology](../modules/histology/spec/index.md) (which specimen a slide came from, and whether a container is the one asked for); [Pathology](../modules/pathology/spec/index.md) (whether a report is complete, which version counts, and who read an older one); [Gerontology](../modules/gerontology/spec/index.md) (a share of deficits with its range, and a change in what somebody can do); [Psychology](../modules/psychology/spec/index.md) (a questionnaire's score, the answers that need somebody now, and a change between two scores); [Radiology](../modules/radiology/spec/index.md) (the questions before a scan, the side, and whether an urgent finding reached somebody); [Neurology](../modules/neurology/spec/index.md) (a time window from when somebody was last well, and an examination with parts nobody could test); [Virology](../modules/virology/spec/index.md) (what a negative test means, and a change in viral load); [Haematology](../modules/haematology/spec/index.md) (a blood group confirmed by two samples, and the last check of a unit of blood); [Gynaecology](../modules/gynaecology/spec/index.md) (whether somebody may be pregnant, and when screening is next due); [Urology](../modules/urology/spec/index.md) (stents and catheters that must come out, and the other kidney before one is operated on). Each holds the two or three rules whose failure is quiet in that specialty, as a library with its own hazard log, on the terms of the first eight: no clinical content is built in, and the tests use invented numbers. No guideline was read for them. No service, UI or storage; no clinician has reviewed them; the record does not call them. They are not the specialty packs of EM-15 below, which need decisions about the record itself.

**Four more (2026-12-25).** [Nephrology](../modules/nephrology/spec/index.md) (a rise in a kidney marker from somebody's own usual value, and when dialysis was last done in full); [Physiology](../modules/physiology/spec/index.md) (whether a measurement of the body can be used, and a fall in a value on standing up); [Kinesiology](../modules/kinesiology/spec/index.md) (a joint compared with the other side, and what somebody may not do yet); [Immunology](../modules/immunology/spec/index.md) (an allergy label that stands until it is removed for a reason, and defences weakened by treatment). They stand on the terms of the eleven above: no clinical content is built in, no guideline was read, no clinician has reviewed them, there is no service, UI or storage, and the record does not call them.

**Eight more (2026-12-25).** [Dermatology](../modules/dermatology/spec/index.md) (a mark on the skin compared with last time, and whether this is the place that was biopsied); [Ophthalmology](../modules/ophthalmology/spec/index.md) (sight compared with last time, and the last check of a lens before it goes into an eye); [Gastroenterology](../modules/gastroenterology/spec/index.md) (whether "nothing found" came from a whole examination, and whether a feeding tube may be used); [Cardiology](../modules/cardiology/spec/index.md) (two blood samples compared for a change, and a medicine that must go on while a stent is new); [Endocrinology](../modules/endocrinology/spec/index.md) (a glucose reading and the check after a low one, and whether somebody may depend on steroid medicine); [Otolaryngology](../modules/otolaryngology/spec/index.md) (whether somebody breathes only through an opening in the neck, and hearing compared with last time); [Neonatology](../modules/neonatology/spec/index.md) (the age of a baby born early, and a limit that depends on the age in hours); [Rheumatology](../modules/rheumatology/spec/index.md) (the time between two doses of a medicine that is not taken daily, and the blood tests before the next supply). The same terms hold for them.

**Three more (2026-12-25).** [Anaesthetics](../modules/anaesthetics/spec/index.md) (how long somebody has gone without food and drink, and how much local anaesthetic they have had from everyone); [Obstetrics](../modules/obstetrics/spec/index.md) (the blood that a woman has lost, added up, and how far a pregnancy is from the one agreed due date); [Geriatrics](../modules/geriatrics/spec/index.md) (whether blood pressure falls on standing, and how much the medicines somebody takes add up to). They stand on the same terms: no clinical content is built in, no guideline was read, no clinician has reviewed them, there is no service, UI or storage, and the record does not call them. Obstetrics is beside the maternity and neonatal module, which holds the early-warning chart, and geriatrics beside gerontology, which holds shares of deficits and what somebody can do.

**A standalone care pathway module (2026-12-21).** [`modules/care-pathway`](../modules/care-pathway/spec/index.md) is a registry of clinical care pathway identities (not their content, and it runs no pathway) with explainable duplicate matching: a matcher library, an Axum and `axa` service with PostgreSQL, a SvelteKit UI and three vendored libraries. It was copied from another repository and renamed. The record does not call it, no clinician has reviewed its matching, and its database suites, browser tests and container build have not been run here.

**A standalone patient administration module (2026-12-20).** [`modules/patient-administration-system`](../modules/patient-administration-system/spec/index.md) is the Patient Administration System (PAS) the boundary below describes: appointments, waiting lists, reminders, transport, an HL7 v2 feed, a FHIR R5 facade, a UI and two patient apps, with its own specification, hazard log and backlog. Bringing it in does not settle OQ-PA1: the record does not call it, the scheduling port is not built, and no clinical safety officer has reviewed it.

**Boundary with the Patient Administration System (PAS)** (OQ-PA1, **proposed 2026-10-23, awaiting the maintainer**). The
PAS is a separate, administrative system (appointments, waiting lists and RTT clocks, reminders and letters, referral
administration, transport) that holds only opaque person ids. The EHR must also run without it, so it keeps a minimal
scheduler behind a **scheduling port** that the PAS can implement.

| Area | EHR owns | PAS owns when present | Meeting point |
|---|---|---|---|
| Clinical record, `Encounter`, orders, results, notes | all | nothing | PAS check-in opens or updates the EHR `Encounter` (PA-8) |
| Appointments, slots, schedules | a minimal scheduler (CA-4) used only without a PAS | all of it | the scheduling port; the EHR shows the age of what it displays |
| Waiting lists, RTT clocks, clinical priority dates | display only (PA-15) | all | read through the port |
| Referrals | the clinical request and its closed loop (CA-3) | administrative status, triage outcome, redirects | external reference on both sides |
| Suspicion along a referral (required 2026-11-09) | the suspected condition, point of suspicion, grounds, what the patient was told, and the outcome | **must track it**: carry it through triage, redirection and rebooking, and start and stop any clock from it ([suspicion](referral-suspicion/index.md)) | the suspicion's id on the referral; RS-1 to RS-5 |
| Reminders, letters delivery, transport | none | all | the outbound choke point (PA-13) applies to the EHR's own messages |
| Patient portal | clinical content: results, letters, messages, record download, proxy access to the record (CA-5) | booking, rebooking and reply links | the portal reads appointments through the port |
| ADT and bed occupancy | the clinical admission and a minimal bed board (CA-1) | administrative ADT events where it runs | HL7 ADT inbound (OR-3) |
| Person identity | the matcher and MPI (ID-*) | an opaque `person_id` from `person-service` | the identity link (PA-2) |

Until the maintainer confirms, nothing here is built, and the CA items keep their text with a note.

**Specialty modules watch (EM-15, post-1.0, 2026-12-13; a scope note, no module code).** Maternity, paediatrics, mental
health and community care are not in the 1.0 claim ([module map](19-module-map.md)). Each would be a specialty pack
([care settings §8](care-settings.md)) plus the core changes named here; none is designed or reviewed by a clinician.

| Area | What the model already allows | What it would need |
| --- | --- | --- |
| Maternity | A record per person, so mother and baby are separate patients; the pathway-first model ([5.2.1](05-domain-model.md), not built); sensitivity labels | A link between mother and baby records, and one birth event written into both; pregnancy as a pathway; the decisions in [maternity](maternity/index.md) (OQ-MT1) |
| Paediatrics | Identity by birth date; a proxy relationship in the access policy (`Relationship::Proxy`); triage shows a paediatric score beside the category and never changes it | Age-specific vital-sign ranges and an early-warning score for children; growth charts; weight-based dosing checks; rules for when a parent's proxy access ends or narrows for an adolescent (CA-5) |
| Mental health | The `PSY` sensitivity label and consent decisions that withhold disclosure; [suicide watch](suicide-watch/index.md) as a design | Legal status under each country's mental health law (as a country pack); risk assessments and care plans with review dates; the comparison in [Access Rio](access-rio/index.md) |
| Community | The pathway model; [care settings §5](care-settings.md) lists where the project assumes a hospital; [virtual ward](virtual-ward/index.md); [mobile viewability](mobile-viewability.md) | Caseloads and home visits (scheduling is the PAS's, OQ-PA1); working offline in a patient's home, which is not designed |

**Ideas from the PAS not taken (PA-17, 2026-12-13; recorded so the question is not asked again).** From the
Patient Administration System's documents (plan.md §18), these are not planned here: (1) **group consultations** (slot
capacity for many patients in one appointment), because scheduling belongs to the PAS and this record keeps no scheduler
unless OQ-PA1 chooses one; (2) **red, amber and green tolerances** on operational figures, because a colour without an
owner, a threshold and a balancing measure misleads, and the metric registry (AN-4) requires all three before any
threshold is drawn; (3) **Welsh referral-to-treatment rules**, because they are one nation's administrative rules owned by
its PAS, and a deployer elsewhere would have to undo them; (4) **feeds to the Welsh national patient app and its patient-
reported outcome (PROMs) service**, because they are one nation's integrations owned by the PAS. PROMs as a patient-app
feature are a separate question, waiting on a review of the third-party processor (plan.md §39). Any of these can come
back if a deployer needs it, through a pack or a port, not in the core.

**Considered and not adopted (PR-8, 2026-11-04; recorded so the question is not asked again).** (1) A weekly scheduled
mutation-testing run: mutation testing stays a by-hand acceptance line (`matcher/tests/fields.rs` records the killed mutants), because a run over the whole
workspace is slow and its survivors need a person to judge; revisit if a faster tool or a clinical reason appears. (2) Appointment and bed management beyond the minimal
scheduler and bed board above, waiting-list validation, patient-initiated follow-up (PIFU), transport and reminder ladders: these are
Patient Administration System scope under the table above and are not built here. A referral timeout only puts the referral on its sender's list; it sends no reminder.
Not adopted is a decision of the repository's author, not of a clinical safety officer or a user; reopen it with a new reason.

**Medical device boundary.** Calculators and AI that make diagnostic or therapeutic decisions may be Software as a
Medical Device (UK MDR 2002). Such features stay in a separate module behind a flag, with a regulatory assessment
first (OQ-6).
