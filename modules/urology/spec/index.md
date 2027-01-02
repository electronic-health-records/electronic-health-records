# Urology — Living Specification

> Source of truth for this module. The crate's own [spec](../urology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A stent that nobody took out can cost a kidney years later, and an operation on somebody's only working kidney can cost their life. This module holds both rules: a temporary device stays on the list until somebody records that it came out, and what is known of the other kidney is said before an operation on one.

## Scope

**Built:** `device`: where each temporary device stands, and the list of those still in; `kidney`: what is known of the other kidney.

**Not built:** any time a device may stay, measures of kidney function, bladder charts, prostate tests, stones, cancer follow-up, reminders; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| URO-1 | A device is out only when somebody recorded that it came out, not before it was put in. Otherwise it stays on the list. A word for nothing (`unknown`, `N/A`) names nobody and is no source. |
| URO-2 | A device with no time to come out, or that was put in at a time nobody knows, is on the list as not planned. It is never "in time". |
| URO-3 | The list puts what is overdue first, then what is not planned, then what is in time, by its date. |
| URO-4 | Before an operation on one kidney the other is said to work only when that is recorded. Absent, not working and not known are told apart, and a side nobody named is told. |
| URO-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| URO-OQ-1 | How long may each kind of device stay, and who is told when that time is over? | clinical safety officer |
| URO-OQ-2 | Which measure says that a kidney works well enough? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
