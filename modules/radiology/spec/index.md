# Radiology — Living Specification

> Source of truth for this module. The crate's own [spec](../radiology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Three things in imaging hurt people without anybody noticing at the time: an implant nobody mentioned, the wrong side, and an urgent finding that was written down and never read. This module holds a rule for each. A question nobody asked is not a "no", and a finding is told only when the person responsible repeats it back.

## Scope

**Built:** `screening`: what is against a scan, from the questions asked and the implants known; `side`: the side asked for, examined and reported; `finding`: whether an urgent finding was told, and until when.

**Not built:** any list of questions, dose tracking, contrast rules, kidney function, protocols, images, DICOM, orders, reports; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| RAD-1 | A scan has nothing against it only when each question was answered "no", by a named person (`unknown` or `N/A` names nobody), within the time the caller allows, and somebody asked about implants. Yes, not known and not asked each need a person to decide. |
| RAD-2 | An implant that is unsafe stops the scan. One that is safe under conditions, or whose safety is not known, needs a person to decide. |
| RAD-3 | The side asked for, examined and reported agree only when all three are recorded and the same. |
| RAD-4 | An urgent finding is told only when the person responsible for it repeated it back, not before it was found. Telling anybody else leaves it open, and past its time it is overdue. |
| RAD-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| RAD-OQ-1 | Which questions does a site ask for each kind of scan, and for how long does an answer hold? | clinical safety officer |
| RAD-OQ-2 | Which findings are urgent, and how soon must each be told? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
