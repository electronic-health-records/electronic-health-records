# Psychology — Living Specification

> Source of truth for this module. The crate's own [spec](../psychology-measures-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A questionnaire can hold one answer that matters more than its total: somebody says that they think of ending their life, and the sum looks mild. This module scores a questionnaire the caller supplies, and keeps such answers apart from the score. Left blank, that question is "not known", never "no".

## Scope

**Built:** `score`: a total or its range, and the answers that need somebody now; `change`: a change between two scores of one questionnaire.

**Not built:** any questionnaire, cut-offs or severity bands, risk assessment, therapy notes and who may read them, appointments, crisis plans; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| PSY-1 | A total is given only when each question has an answer on its scale. Otherwise the answer is the lowest and the highest it can be. |
| PSY-2 | A question may be marked as needing somebody from a certain answer. Such an answer is raised by itself, whatever the total is and also when there is no total. A word for nothing (`unknown`, `N/A`) names nobody and is no source. |
| PSY-3 | A marked question with no usable answer is not known. Nothing to raise is said only when each marked question was answered below its mark. |
| PSY-4 | Two scores are compared only when both are of the same questionnaire and version and the first is earlier. A change smaller than the caller's least change is "too small to tell", not "the same". A word for nothing names neither a questionnaire nor a version. |
| PSY-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| PSY-OQ-1 | Which questionnaires may a site use? Most are under a licence, and none is built in. | clinical safety officer |
| PSY-OQ-2 | Who is told of a raised answer, and how soon? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
