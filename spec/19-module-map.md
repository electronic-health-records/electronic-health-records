## 19. Module map

**Proposed 2026-10-24, not yet confirmed by the maintainer** (OQ-M1). The groups come from plan.md §17.2, whose sources
are search summaries and a pasted list, so details marked uncertain there stay uncertain. Nothing here is built. The
column "Slot" is a proposal: **1.0** means already in the 1.0 claim, **M7** means planned before the 1.0 candidate (M8),
**post-1.0** means named so nobody assumes otherwise. A module that is only a form still changes what a clinician sees,
so every module in 1.0 or M7 gets hazard rows (EM-16) before its code.

| Module group | Slot | Tasks | Notes |
|---|---|---|---|
| Clinical documentation | 1.0 | DO-1 to DO-8 | covered |
| Orders and results | 1.0 | OR-1 to OR-6 | covered |
| e-Obs and NEWS2 | 1.0 | DO-5, RC-11 | covered |
| Patient portal | M7 | CA-5 | covered |
| Mobile viewability | now (UI) | XP-1 to XP-4 | see [mobile viewability](mobile-viewability.md) |
| Setting profiles, specialty packs | after CA-1, CA-2 | XP-5 to XP-7, XP-10, XP-11 | OQ-ST1, OQ-SP1 |
| Clinician pathway design | after CA-2 | XP-12 to XP-14 | OQ-CP3 |
| Privacy-preserving analysis | post-1.0 | XP-8, XP-9 | OQ-HE1, DPO |
| Death and bereavement | before any letter or portal | BV-1 to BV-8, SG-1 to SG-5 | OQ-BV1, OQ-SG1 |
| Suicide watch, enhanced observation | SW-1 now; the rest with co-design | SW-1 to SW-7 | OQ-SW1 |
| Trauma: temporary identity, history, pathways | TT-1 now; the rest after review | TT-1 to TT-7 | OQ-TT1 |
| Roles, assignments, privacy monitoring | after SE-1 | RA-1 to RA-7 | OQ-2 |
| Protected information | PI-1 before SE-4 | PI-1 to PI-9 | OQ-PI1 to OQ-PI6 |
| Care home integration | after CA-2 | HM-1 to HM-5 | [care homes](care-homes/index.md) |
| Virtual ward, step-down discharge | after CA-2 | VW-1 to VW-6 | OQ-PC1 |
| Clinical safety measures | now (reports), after AS-1 | SM-1 to SM-5 | OQ-2 |
| Maternity | decision first | MT-1 to MT-4 | OQ-MT1 |
| Bulk import, `$export`, data quality | M2 onward | DX-1 to DX-10 | OQ-DE*, OQ-DQ*, OQ-MS* |
| Training environment and overlay | TO-1 before any demonstration | TO-1 to TO-9 | OQ-TR* |
| Care pathways and plans, referrals, scheduling, ADT | M7 | CA-1 to CA-4 | scheduling follows OQ-PA1 |
| eMAR (closed-loop administration) | M7 | EM-2 | OQ-M3 (build or integrate scanning) |
| Nursing assessments and risk tools | M7 | EM-3 | OQ-M2 (licences) |
| Discharge summary and clinic letters | M7 | EM-8 | PRSB standard uncertain |
| Fluid balance | post-1.0; entries, the balance of a period and a section on the patient page built 2026-12-24 | EM-4 | simple, but not required for the claim |
| Bed flow | post-1.0 | EM-5 | CA-1 keeps a minimal board |
| Handover list | post-1.0 | EM-13 | |
| Specimen collection and labelling | post-1.0 | EM-6 | wrong blood in tube is a never event; revisit first |
| Imaging link | post-1.0 | EM-7 | link out only, no images stored |
| Virtual consultations | post-1.0 | EM-9 | link out only |
| Perioperative | post-1.0 | EM-10 | |
| Critical care and device feeds | post-1.0 | EM-11 | medical-device territory (OQ-6); [device readings](device-readings/index.md) |
| Emergency department board and triage | post-1.0 | EM-12, TR-1 to TR-13 | OQ-T2 |
| Maternity, paediatrics, mental health, community | post-1.0 | EM-15 | scope note only |
| Lessons from Welsh national health systems | WL-1, WL-2 now; the rest with their parent items | WL-1 to WL-12 | OQ-WL1, OQ-WL2; [Welsh national health systems](wales/index.md) |
| Suspicion along a referral | with CA-3 | RS-1 to RS-5 | PAS boundary; [suspicion](referral-suspicion/index.md) |
| Revenue cycle management | outside the record | RV-1 to RV-7 | a [standalone library](../modules/revenue-cycle-management-service/revenue-cycle-management/spec/index.md), built, with a stateless [service](../modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/spec/index.md) and a [UI](../modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/spec/index.md) that have no sign-in; the record does not use it (OQ-PP4) |
| Intensive care unit | outside the record | [its own backlog](../modules/intensive-care-unit/tasks.md) | a [standalone module](../modules/intensive-care-unit/spec/index.md): scores (SOFA, CAM-ICU, ICU Liberation bundle, validated readings), a stateless service and a UI; no storage; the record does not call it (ICU-OQ-4) |
| Laboratory | outside the record | [its own backlog](../modules/laboratory/tasks.md) | a [standalone module](../modules/laboratory/spec/index.md): a result flag and a delta check; no service, UI or storage; no clinical content built in |
| Pharmacy | outside the record | [its own backlog](../modules/pharmacy/tasks.md) | a [standalone module](../modules/pharmacy/spec/index.md): allergy, interaction and renal checks and a reconciliation; no service, UI or storage; no clinical content built in |
| Emergency department | outside the record | [its own backlog](../modules/emergency-department/tasks.md) | a [standalone module](../modules/emergency-department/spec/index.md): a time-to-treatment clock and a tracking-board order; no service, UI or storage; no clinical content built in |
| Operating theatre | outside the record | [its own backlog](../modules/operating-theatre/tasks.md) | a [standalone module](../modules/operating-theatre/spec/index.md): a checklist phase and a count reconciliation; no service, UI or storage; no clinical content built in |
| Maternity and neonatal | outside the record | [its own backlog](../modules/maternity-neonatal/tasks.md) | a [standalone module](../modules/maternity-neonatal/spec/index.md): a banded early-warning chart as data; no service, UI or storage; no clinical content built in |
| Paediatrics | outside the record | [its own backlog](../modules/paediatrics/tasks.md) | a [standalone module](../modules/paediatrics/spec/index.md): a weight-based dose, a new weight compared with the last one, and the choice of a chart by age; no service, UI or storage; no clinical content built in |
| Task management and handover | outside the record | [its own backlog](../modules/task-management/tasks.md) | a [standalone module](../modules/task-management/spec/index.md): a validated workflow, a due state, handover acknowledgement; no service, UI or storage; no clinical content built in |
| Care pathway | outside the record | [its own backlog](../modules/care-pathway/tasks.md) | a [standalone module](../modules/care-pathway/spec/index.md): a registry of pathway identities (not content) with explainable duplicate matching; matcher, service and UI; unreviewed |
| Patient flow | outside the record | [its own backlog](../modules/patient-flow/tasks.md) | a [standalone module](../modules/patient-flow/spec/index.md): bed availability, a census with unknowns, discharge readiness; no service, UI or storage; no clinical content built in |
| Vaccinations | the record's service and clinician UI, over a module of rules | RC-5; [its own backlog](../modules/vaccinations/tasks.md) | the record keeps doses given, not given or none before (RC-5, H-109) and works out where a person stands in the schedule, by a [module](../modules/vaccinations/spec/index.md): the next dose of a course, the questions before a dose, whether a vial may be used, and tracing a withdrawn batch; the UK's published childhood schedule built in, unreviewed |
| Nutrition | the record's service and clinician UI, over a module of rules | EM-3, in part; [its own backlog](../modules/nutrition/tasks.md) | the record keeps nutrition assessments (EM-3, H-110) and says what the published GLIM criteria, unreviewed, say of each, by a [module](../modules/nutrition/spec/index.md); that module's rules for a screening score, food against a diet order, intake against a target and the check of a feeding tube are not used by the record |
| Oncology | outside the record | [its own backlog](../modules/oncology/tasks.md) | a [standalone module](../modules/oncology/spec/index.md): whether a cycle of treatment may start, and a lifetime dose; no service, UI or storage; no clinical content built in |
| Histology | outside the record | [its own backlog](../modules/histology/tasks.md) | a [standalone module](../modules/histology/spec/index.md): which specimen a slide came from, and whether a container is the one asked for; no service, UI or storage; no clinical content built in |
| Pathology | outside the record | [its own backlog](../modules/pathology/tasks.md) | a [standalone module](../modules/pathology/spec/index.md): whether a report is complete, which version counts, and who read an older one; no service, UI or storage; no clinical content built in |
| Gerontology | outside the record | [its own backlog](../modules/gerontology/tasks.md) | a [standalone module](../modules/gerontology/spec/index.md): a share of deficits with its range, and a change in what somebody can do; no service, UI or storage; no clinical content built in |
| Psychology | outside the record | [its own backlog](../modules/psychology/tasks.md) | a [standalone module](../modules/psychology/spec/index.md): a questionnaire's score, the answers that need somebody now, and a change between two scores; no service, UI or storage; no clinical content built in |
| Radiology | outside the record | [its own backlog](../modules/radiology/tasks.md) | a [standalone module](../modules/radiology/spec/index.md): the questions before a scan, the side, and whether an urgent finding reached somebody; no service, UI or storage; no clinical content built in |
| Neurology | outside the record | [its own backlog](../modules/neurology/tasks.md) | a [standalone module](../modules/neurology/spec/index.md): a time window from when somebody was last well, and an examination with parts nobody could test; no service, UI or storage; no clinical content built in |
| Virology | outside the record | [its own backlog](../modules/virology/tasks.md) | a [standalone module](../modules/virology/spec/index.md): what a negative test means, and a change in viral load; no service, UI or storage; no clinical content built in |
| Haematology | outside the record | [its own backlog](../modules/haematology/tasks.md) | a [standalone module](../modules/haematology/spec/index.md): a blood group confirmed by two samples, and the last check of a unit of blood; no service, UI or storage; no clinical content built in |
| Gynaecology | outside the record | [its own backlog](../modules/gynaecology/tasks.md) | a [standalone module](../modules/gynaecology/spec/index.md): whether somebody may be pregnant, and when screening is next due; no service, UI or storage; no clinical content built in |
| Urology | outside the record | [its own backlog](../modules/urology/tasks.md) | a [standalone module](../modules/urology/spec/index.md): stents and catheters that must come out, and the other kidney before one is operated on; no service, UI or storage; no clinical content built in |
| Nephrology | outside the record | [its own backlog](../modules/nephrology/tasks.md) | a [standalone module](../modules/nephrology/spec/index.md): a rise in a kidney marker from somebody's own usual value, and when dialysis was last done in full; no service, UI or storage; no clinical content built in |
| Physiology | outside the record | [its own backlog](../modules/physiology/tasks.md) | a [standalone module](../modules/physiology/spec/index.md): whether a measurement of the body can be used, and a fall in a value on standing up; no service, UI or storage; no clinical content built in |
| Kinesiology | outside the record | [its own backlog](../modules/kinesiology/tasks.md) | a [standalone module](../modules/kinesiology/spec/index.md): a joint compared with the other side, and what somebody may not do yet; no service, UI or storage; no clinical content built in |
| Immunology | outside the record | [its own backlog](../modules/immunology/tasks.md) | a [standalone module](../modules/immunology/spec/index.md): an allergy label that stands until it is removed for a reason, and defences weakened by treatment; no service, UI or storage; no clinical content built in |
| Dermatology | outside the record | [its own backlog](../modules/dermatology/tasks.md) | a [standalone module](../modules/dermatology/spec/index.md): a mark on the skin compared with last time, and whether this is the place that was biopsied; no service, UI or storage; no clinical content built in |
| Ophthalmology | outside the record | [its own backlog](../modules/ophthalmology/tasks.md) | a [standalone module](../modules/ophthalmology/spec/index.md): sight compared with last time, and the last check of a lens before it goes into an eye; no service, UI or storage; no clinical content built in |
| Gastroenterology | outside the record | [its own backlog](../modules/gastroenterology/tasks.md) | a [standalone module](../modules/gastroenterology/spec/index.md): whether "nothing found" came from a whole examination, and whether a feeding tube may be used; no service, UI or storage; no clinical content built in |
| Cardiology | outside the record | [its own backlog](../modules/cardiology/tasks.md) | a [standalone module](../modules/cardiology/spec/index.md): two blood samples compared for a change, and a medicine that must go on while a stent is new; no service, UI or storage; no clinical content built in |
| Endocrinology | outside the record | [its own backlog](../modules/endocrinology/tasks.md) | a [standalone module](../modules/endocrinology/spec/index.md): a glucose reading and the check after a low one, and whether somebody may depend on steroid medicine; no service, UI or storage; no clinical content built in |
| Otolaryngology | outside the record | [its own backlog](../modules/otolaryngology/tasks.md) | a [standalone module](../modules/otolaryngology/spec/index.md): whether somebody breathes only through an opening in the neck, and hearing compared with last time; no service, UI or storage; no clinical content built in |
| Neonatology | outside the record | [its own backlog](../modules/neonatology/tasks.md) | a [standalone module](../modules/neonatology/spec/index.md): the age of a baby born early, and a limit that depends on the age in hours; no service, UI or storage; no clinical content built in |
| Rheumatology | outside the record | [its own backlog](../modules/rheumatology/tasks.md) | a [standalone module](../modules/rheumatology/spec/index.md): the time between two doses of a medicine that is not taken daily, and the blood tests before the next supply; no service, UI or storage; no clinical content built in |
| Anaesthetics | outside the record | [its own backlog](../modules/anaesthetics/tasks.md) | a [standalone module](../modules/anaesthetics/spec/index.md): how long somebody has gone without food and drink, and how much local anaesthetic they have had from everyone; no service, UI or storage; no clinical content built in |
| Obstetrics | outside the record | [its own backlog](../modules/obstetrics/tasks.md) | a [standalone module](../modules/obstetrics/spec/index.md): the blood that a woman has lost, added up, and how far a pregnancy is from the one agreed due date; no service, UI or storage; no clinical content built in |
| Geriatrics | outside the record | [its own backlog](../modules/geriatrics/tasks.md) | a [standalone module](../modules/geriatrics/spec/index.md): whether blood pressure falls on standing, and how much the medicines somebody takes add up to; no service, UI or storage; no clinical content built in |
| Patient administration | outside the record | [its own backlog](../modules/patient-administration-system/tasks.md) | a [standalone module](../modules/patient-administration-system/spec/index.md): the PAS of the boundary in [scope](02-scope.md), with its own hazard log; the record does not call it, and the scheduling port is not built (OQ-PA1) |
| Clinical decision support | outside the record | [its own backlog](../modules/clinical-decision-support/tasks.md) | a [standalone module](../modules/clinical-decision-support/spec/index.md): NEWS2, rules as data, a CDS Hooks service and a UI, with no sign-in and its own hazard log; the record does not use it |

Mapping to DCF and EMRAM is EM-14 and is buyer evidence, not a claim of compliance.
