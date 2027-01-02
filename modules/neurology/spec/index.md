# Neurology — Living Specification

> Source of truth for this module. The crate's own [spec](../neurology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

After a stroke, treatment depends on when it began, and the time somebody was found is often written as if it were that. A coma scale is often recorded for somebody whose eyes are swollen shut or who has a tube in the throat, and a total then says something false. This module holds both rules: the window runs from when the person was last known well, and a scale with a part that could not be tested has no total.

## Scope

**Built:** `window`: whether a time window is open, by when it began or when the person was last known well; `scale`: an examination scale with parts that could not be tested, and its change.

**Not built:** any window, scale or treatment, seizures, imaging, contraindications, stroke team alerts; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| NEU-1 | A window runs from the time it was seen to begin or, if nobody saw it, from the time the person was last known well. The time they were found is never used. |
| NEU-2 | At the end of the window it is closed. With no usable time, or one after now, it is Unknown. |
| NEU-3 | A scale has a total only when each part was scored within its range. A part that could not be tested needs a reason and is never a number. A scale that lists a part twice has no total, and that part is not compared. |
| NEU-4 | Two examinations are compared part by part, only where both were scored. A part that got worse is named also when the total did not change. |
| NEU-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| NEU-OQ-1 | Which windows does a site use, for which treatment, and who keeps them up to date? | clinical safety officer |
| NEU-OQ-2 | How should a part that could not be tested be shown beside the others? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
