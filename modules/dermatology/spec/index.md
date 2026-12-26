# Dermatology — Living Specification

> Source of truth for this module. The crate's own [spec](../dermatology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A mark that nobody could find again is not a mark that is gone, and a biopsy that healed well leaves little to show a surgeon where to cut. This module holds both rules: two looks are compared only when both saw the same mark, and a place is confirmed only from what was written and photographed at the biopsy.

## Scope

**Built:** `change`: a mark on the skin compared with last time; `site`: whether this is the place that was biopsied.

**Not built:** any size or growth that matters, any list of worrying features, reading of photographs, a diagnosis, whole-body maps, wounds, burns, light treatment and its doses; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| DER-1 | Two looks are compared only when both name the same mark and the second came later. Growth that reaches the caller's least growth is told, and so is a mark that looks different at any size. Compare decimal sizes before rounding. Equality counts. An unusable difference cannot rule out growth or hide a known change in appearance. |
| DER-2 | A mark that was looked for and not found is told as not found, never as gone or unchanged. A mark that nobody looked at, or whose look nobody described, is Unknown. |
| DER-3 | A place is confirmed only when the body site and side agree, a photograph from the biopsy was compared by a named person, and the patient does not disagree. |
| DER-4 | Every reason against a place is told, not only the first. A patient whom nobody asked is a reason; one who cannot say is not. |
| DER-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| DER-OQ-1 | Which growth matters, over how long, and which changes in look? | dermatologist |
| DER-OQ-2 | What is enough to confirm a place when no photograph was taken? | dermatologist, surgeon |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
