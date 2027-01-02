# Pathology — Living Specification

> Source of truth for this module. The crate's own [spec](../pathology-reports-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A pathology report decides treatment, and it can be changed after somebody has acted on it. This module holds two rules: a report is complete only when each item its dataset asks for is recorded or said to be impossible to assess, and whoever read an older version is named until they have read the current one.

## Scope

**Built:** `dataset`: what a report still lacks, with items that apply only if another says so; `versions`: the version that counts, and who has read only an older one.

**Not built:** datasets of any kind, coded diagnoses, staging, a report editor, sending a report or a message, second opinions; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| PTH-1 | An item is answered when a value is recorded, or when it cannot be assessed and the reason is given. A blank is not an answer. |
| PTH-2 | An item that applies only if another item has a certain value is undecided while that other item is not recorded, and the report is not complete. The value is matched whatever its capitals; a condition on a blank value is a fault in the dataset. A reading by nobody named (`unknown`, `N/A`) is refused. An item that hangs on an item which does not apply does not apply either; conditions that go round in a circle are a fault in the dataset. |
| PTH-3 | One version counts: the one that nothing replaces, when each version replaces the one before in a single line. Otherwise it is Unknown. |
| PTH-4 | Whoever read an older version and not the one that counts is named, also when the one that counts withdraws the report. |
| PTH-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| PTH-OQ-1 | Which datasets does a site use, under which licence, and who loads a new version? | clinical safety officer |
| PTH-OQ-2 | Is reading enough, or must a changed report be acknowledged? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
