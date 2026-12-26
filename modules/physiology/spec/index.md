# Physiology — Living Specification

> Source of truth for this module. The crate's own [spec](../physiology-measures-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A number on a screen looks true. A probe that slipped, a unit that was swapped and a reading from yesterday all look like the patient, and one reading taken lying down says nothing of what happens when somebody stands. This module holds both rules: a measurement is used only when it is possible, in the right unit and of now, and a fall on standing is ruled out only by readings taken standing for long enough.

## Scope

**Built:** `reading`: whether one measurement can be used, has to be checked or is missing; `posture`: whether a value fell when somebody stood up.

**Not built:** any limit, range or fall that matters, formulas that work out one value from others, waveforms, exercise tests, lung function, devices and their faults, early warning scores (the clinical decision support module has one); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| PHY-1 | A measurement with no value is missing, never zero. |
| PHY-2 | A value outside what the caller says a living body can have, in another unit, of a time after now or taken by nobody is to be checked, and is never usable. One that is too old is told as old. |
| PHY-3 | A fall on standing is told as soon as one reading taken standing shows it, with the greatest fall. Compare decimal values before rounding. Equality counts. An unusable difference prevents DidNot and cannot hide a fall on another reading. |
| PHY-4 | DidNot requires a reading taken standing for as long as the rule asks and every standing reading usable. A non-finite value or difference, a time before standing or an unrepresentable interval gives Unknown unless a usable reading establishes a fall. Report inability to stand separately. No readings give Unknown. |
| PHY-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| PHY-OQ-1 | What can a living body have, for each measurement and age? | clinical safety officer |
| PHY-OQ-2 | Which fall matters, and how long must somebody stand before it is ruled out? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
