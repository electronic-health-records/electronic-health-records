# Hormone therapy — Living Specification

> Source of truth for this module. The crate's own [spec](../hormone-therapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Some hormones do harm when they are taken alone, and a hormone level means nothing when the blood was taken at the wrong hour after a dose. Both look right on a screen: the hormone is on the list, and the level is a number. This module holds both rules: a hormone without its companion is told, and a sample is usable only when the time of the dose and of the last change of dose are known.

## Scope

**Built:** `companion`: whether a hormone that must not be taken alone has its companion beside it; `sample`: whether a blood sample for a hormone level was taken at the right time after a dose that had settled.

**Not built:** any hormone or companion, any time after a dose, whether a level is right, which hormone or dose somebody should have, who should not have hormones, screening before and during treatment, sugar and steroid treatment (the endocrinology module holds them); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| HMT-1 | A hormone with none of its companions is told as Missing, when somebody found that the person needs one and every medicine on the list has a name. |
| HMT-2 | No companion is needed only when a named person found that. Nobody having asked is Unknown. |
| HMT-3 | A list that nobody took is Unknown, and is never an empty list. |
| HMT-4 | A blood sample is Usable only when the last dose and the last change of dose are known, and both were at the times that the caller's rule asks for. One that is known to be at the wrong time is told so, whatever else is not known. |
| HMT-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| HMT-OQ-1 | Which hormones need a companion, for whom, and does it have to be the right dose and for enough days? | endocrinologist or gynaecologist |
| HMT-OQ-2 | When should blood be taken for each way of giving each hormone, and how long does a dose need to settle? | endocrinologist or gynaecologist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
