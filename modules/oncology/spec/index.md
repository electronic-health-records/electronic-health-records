# Oncology — Living Specification

> Source of truth for this module. The crate's own [spec](../oncology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Two things go wrong quietly in cancer treatment: a cycle starts on blood tests that are old or missing, and a lifetime limit is passed because earlier treatment elsewhere was never counted. This module holds both rules. A check nobody made is not a pass, and a history nobody established is not a zero.

## Scope

**Built:** `cycle`: what stops a cycle and what is not known, against a protocol the caller supplies; `cumulative`: a lifetime dose as Within, Over or Unknown.

**Not built:** protocols, regimens, doses or limits of any kind, dose calculation, staging, multidisciplinary meetings, prescribing; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| ONC-1 | A cycle is clear only when the protocol can be used, the time since the last cycle is known and long enough, and every check the protocol asks for is present, recent and inside its limit. It is then "nothing known against it", not advice to treat. |
| ONC-2 | A check that is missing, too old, dated in the future, in another unit, or recorded twice for one time with two values is unknown, never a pass. A value equal to a limit is inside it. Checks are matched by name without regard to capitals or surrounding space; units are exact. |
| ONC-3 | A lifetime dose is Within only when somebody has established that the history is whole. What is known to be over the limit is Over, whole history or not. A word for nothing (`unknown`, `N/A`) names nobody and is no source. |
| ONC-4 | A course of another agent, in another unit or with no dose makes the answer Unknown; nothing is converted. Capitals do not make another agent. |
| ONC-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| ONC-OQ-1 | Which protocols does a site use, and who reviews the limits before they are loaded? | clinical safety officer |
| ONC-OQ-2 | Should agents of one class count towards one lifetime limit, and who gives the conversion? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
