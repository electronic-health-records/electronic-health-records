# Cardiology — Living Specification

> Source of truth for this module. The crate's own [spec](../cardiology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A blood test taken too soon after chest pain can be steady and mean nothing, and a medicine stopped for a small operation can block a new stent. This module holds both rules: steady is told only when the samples were taken late enough and far enough apart, and a medicine is past its time only when every stent is.

## Scope

**Built:** `serial`: two blood samples compared for a change; `stent`: whether the time that a medicine must go on for a stent has passed.

**Not built:** any test, limit, change or time that matters, reading of an electrocardiogram, a diagnosis, rhythm, blood pressure, heart failure, pacemakers, which medicines a stent needs; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| CAR-1 | Two samples are compared only when they are of one test, in one unit, by one method, and far enough apart. A result below what the method can measure is a range, not zero. A rule with a time below zero is refused. |
| CAR-2 | A change is told only when it reaches the least change for every value a sample may have. Steady is told only when no value could reach it, and when the later sample was taken long enough after the pain began. Compare both ends of the ranges in decimal units. Equality with the least change counts in either direction. |
| CAR-3 | A start of the pain that nobody knows never hides a change, and never allows steady. |
| CAR-4 | A medicine is past its time only when it is for every stent. Stents that nobody asked about, with no date, or of a kind the caller's table does not hold once are Unknown, unless another is known to be too new. |
| CAR-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| CAR-OQ-1 | Which test, change and times does the site use, and for which method? | cardiologist, laboratory |
| CAR-OQ-2 | How long must a medicine go on for each kind of stent, and who may decide otherwise? | cardiologist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
