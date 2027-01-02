# Gynaecology — Living Specification

> Source of truth for this module. The crate's own [spec](../gynaecology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Two questions are often answered by a guess: is this person pregnant, and is their screening up to date? This module holds both rules. Nobody is taken as not pregnant without evidence that is recent enough, and the answer is never worked out from age or recorded sex. A sample that could not be read does not count as a screening test.

## Scope

**Built:** `pregnancy`: pregnant, not pregnant until a time, or may be; `recall`: when the next screening test is due, from the last one that could be read.

**Not built:** any interval, test or rule of evidence, contraception, fertility, colposcopy, menopause, sending invitations, pregnancy care (see the maternity and neonatal module); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| GYN-1 | Somebody is "not pregnant" only by evidence that still holds: a negative test within the caller's time, what the person said if the caller accepts that, or a recorded reason why it cannot be, with who recorded it. Otherwise they "may be". A word for nothing (`unknown`, `N/A`) names nobody and is no source. |
| GYN-2 | A pregnancy on record stands until its end is recorded. Later evidence against it, with no end recorded, does not remove it: they may be. |
| GYN-3 | Nothing is worked out from age or from recorded sex. Neither is an input. |
| GYN-4 | A next test is counted from the newest one that could be read. One that could not be read needs a repeat, one with no result is waited for, and a result the caller gives no interval for needs a person. |
| GYN-5 | Recall stops only for a reason, given by a named person. A word for nothing (`unknown`, `N/A`) names nobody and is no source. |
| GYN-6 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| GYN-OQ-1 | For how long does a negative test hold, and when is what the person says enough? | clinical safety officer |
| GYN-OQ-2 | Which screening programme and which intervals does a site use, and who keeps them up to date? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
