# Intensive Care Unit — Living Specification

> Source of truth for the contract between this module's projects and the rest of the repository. The crate's own [spec](../intensive-care-unit-scores-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any threshold, rule or word here.

## Purpose

An ICU is a place of high-frequency data, continuous drug infusions that are changed by the hour, and protocols that are easy to skip when busy. A record for it needs four things a ward record does not: a flowsheet that keeps what a device streamed apart from what a nurse validated, medication records that follow a changing infusion rate, severity scores that say when they do not know, and bundles that cannot be ticked by leaving them blank. This module starts with the parts that are pure rules, so they can be tested to the edge before any screen or storage exists.

## Scope

**Built:** the scores crate (the original SOFA score, the CAM-ICU delirium screen with RASS, the ICU Liberation bundle record, and the rule that only a validated reading is charted); a stateless [service](../intensive-care-unit-service-with-rust/spec/index.md) over it (Axum and `axa`, loopback only, no sign-in); and a [UI](../intensive-care-unit-ui-with-svelte/spec/index.md) (SvelteKit 3 on the Lily Design System) with a SOFA, a CAM-ICU and a bundle form.

**Not built:** storage, sign-in, a flowsheet screen, device integration, medication titration, a ventilator record, fluid balance, alerts, APACHE, SOFA-2, paediatric scores. They are in [tasks](../tasks.md) in the order the task notes list them.

**Adult only.** The thresholds are adult thresholds, and the crate has no age field (H-009).

**Descriptions, not verdicts.** SOFA describes organ dysfunction and CAM-ICU screens for delirium. Neither is a prognosis or a triage tool, and nothing here may be used to ration care (H-006).

**Standalone.** The record does not call this module and it does not call the record. Whether it ever reads observations from the record, or the record calls it, is ICU-OQ-4.

**SOFA input (AD-25).** A field the calculator does not recognise in the request or its `vasopressors` object stops the calculation. The service returns HTTP 422. A caller may still omit an optional field or send null. The current calculation can give a total without urine output. Whether it should do so remains open for clinical review ([OQ-AD4](../../../spec/16-open-questions.md)).

## Sources, and what was not read

- SOFA: the table as reproduced in Singer et al., JAMA 2016 (Sepsis-3), from Vincent et al., Intensive Care Med 1996. Checked on 2026-12-21 against the Merck Manual's reproduction and journal reproductions found by search. **The primary papers were not read.** The 2025 revision, SOFA-2, changes several thresholds and is not implemented.
- CAM-ICU: Ely et al., Crit Care Med 2001, and the training manual worksheet. Checked against search summaries. The worksheet is published by Vanderbilt with its own terms of use, which were not read (ICU-OQ-1).
- RASS: Sessler et al., Am J Respir Crit Care Med 2002. Checked against search summaries.
- ICU Liberation bundle: the Society of Critical Care Medicine's A to F elements. Checked against search summaries of its pages.
- The figures about alert load (over 1,300 data points and about 187 alerts per patient a day) come from the task notes and were not checked.

## Open questions

| Id | Question | Who |
|---|---|---|
| ICU-OQ-1 | Under what terms may these scores be reproduced and published (the CAM-ICU worksheet and training materials are Vanderbilt's)? The crate is not published until this is answered | maintainer |
| ICU-OQ-2 | In the SI columns of the SOFA table a bilirubin of 204 is in one band and 205 in the next, and a creatinine of 440 and 441 likewise; what is a value between them? The crate places it in the band that starts at or below it | clinical safety officer |
| ICU-OQ-3 | Original SOFA or SOFA-2 (2025), or both, and which does a site choose? They must never be mixed in one trend | clinician |
| ICU-OQ-4 | Does the record call this module, or this module read from the record, or neither? Same shape as OQ-PA1 | maintainer |
| ICU-OQ-5 | Who may validate a device reading (a registered nurse, a healthcare assistant under supervision)? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): eleven hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
