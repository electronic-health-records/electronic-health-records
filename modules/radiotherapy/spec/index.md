# Radiotherapy — Living Specification

> Source of truth for this module. The crate's own [spec](../radiotherapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A course of radiotherapy is many small doses, so the ways to go wrong are to give one too many, two too close, or one to last week's plan; and a part of the body that was treated years ago, elsewhere, cannot take the same dose again. This module holds both rules: the next treatment is counted against the plan in force, and earlier radiation that nobody asked about is Unknown and never "none".

## Scope

**Built:** `fraction`: whether the next treatment of a course may be given; `earlier`: the dose to one part of the body added to what it had before.

**Not built:** any number, dose, gap or limit, making doses of different sizes alike so that they can be added (the caller has to), the plan itself and whether it fits today's scan, which side or place (the radiology module holds sides), making up for treatments that were missed, the machine and its checks, side effects; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| RDT-1 | The next treatment has a number only when every one so far is known, was whole, and was long enough ago. When as many were given as were prescribed, the course is Complete, whatever else is not known, unless one of them was broken off, which is told instead. |
| RDT-2 | A plan that is not the version in force is told. One treatment that was broken off is told, and somebody has to say what is to be made up. |
| RDT-3 | Earlier doses to the same part of the body are added to the new one. Over is told as soon as the known doses are over, whatever else is not known. |
| RDT-4 | Nobody having asked about earlier radiotherapy is Unknown. Other parts that were treated are named: one may overlap this one. |
| RDT-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| RDT-OQ-1 | How does a site make doses of different sizes alike, and which limit does it hold for which part of the body? | clinical oncologist and medical physicist |
| RDT-OQ-2 | What is the least time between two treatments, and who says what is made up after one was broken off? | clinical oncologist and medical physicist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
