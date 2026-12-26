# Ophthalmology — Living Specification

> Source of truth for this module. The crate's own [spec](../ophthalmology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

An eye that can no longer read any letter has no number, and a blank is easily read as no change. A lens of the wrong power looks like the right one. This module holds both rules: losing the letters is told as worse, and a lens is checked against the plan for this patient and this eye, with every difference told.

## Scope

**Built:** `acuity`: sight compared with last time; `lens`: the last check of a lens before it goes into an eye.

**Not built:** any loss that matters, the choice of a lens and its formulas, conversion between charts, pressure in the eye, fields, pictures of the back of the eye, screening in diabetes; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| OPH-1 | Sight is compared only between two tests of the same eye made with the same help (none, own glasses, a pinhole), the second later. On the scale used (logMAR), a higher number is worse. A decimal loss equal to the least loss counts. Report the decimal difference rounded once to the output type. |
| OPH-2 | An eye that read letters and now reads none is worse, with no amount. Two tests that both read no letters, and a test that could not be done, are Unknown. |
| OPH-3 | A lens matches only when the patient, the eye, the model and the power are those of a plan that a named person checked, and it has not expired. Power is a whole number of hundredths, so that no rounding hides a difference. |
| OPH-4 | Every difference is told, not only the first. |
| OPH-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| OPH-OQ-1 | Which loss of sight matters, and over how long? | ophthalmologist |
| OPH-OQ-2 | Who may check a plan for a lens, and may the surgeon be the one? | ophthalmologist, clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
