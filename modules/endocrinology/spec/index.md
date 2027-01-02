# Endocrinology — Living Specification

> Source of truth for this module. The crate's own [spec](../endocrinology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A meter that shows a word because the glucose is too high to measure has not failed, and a body that has had steroid medicine for long can stop making its own. This module holds both rules: a low reading stays open until a later one is not low, and somebody who may depend on steroids is told, also when the treatment has ended.

## Scope

**Built:** `glucose`: a glucose reading and the check after a low one; `steroid`: whether somebody may depend on steroid medicine.

**Not built:** any limit, dose or time, insulin and its doses, conversion between units, treatment of a low glucose, a diagnosis of diabetes, the thyroid, sick-day rules; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| END-1 | A reading is compared with limits in its own unit only. No unit is converted. |
| END-2 | A meter that shows its word for too high or too low to measure gave a reading: high or low. |
| END-3 | A low reading stays open until a later usable reading through now is not low, and becomes overdue after the caller’s deadline. A reading after now cannot close an open low or support No. Return Unknown if one exists and no known low remains open. |
| END-4 | Time on steroid medicine is added up over the caller's look-back, courses that ended and overlapping ones too. More than the caller's time may depend. |
| END-5 | Courses that nobody asked about, or with no known start or end, are Unknown, unless the others are enough by themselves. A course that ends before it began is Unknown, however long ago it says it ended. |
| END-6 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| END-OQ-1 | Which limits and which time to the next check does the site use? | diabetes nurse, endocrinologist |
| END-OQ-2 | How long on steroid medicine, by which route and at which dose, may make somebody depend on it? | endocrinologist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
