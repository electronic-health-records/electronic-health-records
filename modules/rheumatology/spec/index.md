# Rheumatology — Living Specification

> Source of truth for this module. The crate's own [spec](../rheumatology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A medicine that is taken once a week kills when it is taken every day, and the harm it does to blood or liver shows only in tests that somebody has to look at. This module holds both rules: a dose, or an order, that comes too soon after the last is told, and the latest test counts, not the latest good one.

## Scope

**Built:** `spacing`: whether a dose or an order comes too soon; `monitor`: whether the blood tests before the next supply are in order.

**Not built:** any medicine, dose, gap or test, which results are acceptable, scores of how active a disease is, counts of swollen joints, infusions, vaccination before treatment (the immunology module says who is weakened); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| RHE-1 | An order whose doses are closer together than the caller's least gap is too often. One that does not say is Unknown. |
| RHE-2 | A dose is too soon until the least gap has passed since the latest one. Doses that nobody asked about, one with no time and one after now are Unknown, unless a known one is too recent. |
| RHE-3 | For each required test, use the latest result through now. A matching test dated after now gives Future unless the latest result through now already has a problem, which takes priority. No older good result can stand in for a missing, unreviewed, unacceptable or future result. |
| RHE-4 | Every problem with the tests is told. What is acceptable is said by a named person, never worked out here. |
| RHE-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| RHE-OQ-1 | Which medicines are never taken daily, and what is the least gap for each? | pharmacist, rheumatologist |
| RHE-OQ-2 | Which tests, how often, for which medicine, and may a supply go ahead without one? | rheumatologist, pharmacist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
