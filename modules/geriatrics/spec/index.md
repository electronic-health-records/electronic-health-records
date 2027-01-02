# Geriatrics — Living Specification

> Source of truth for this module. The crate's own [spec](../geriatrics-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

An older person falls because their blood pressure drops when they stand, and because several medicines that are each harmless together make them drowsy or confused. Both are missed in the same way: nobody measured, or one medicine was not on the list, and the blank was read as fine. This module holds both rules: no fall in pressure is said only after somebody stood long enough, and a medicine that the table does not hold is Unknown, never nought.

## Scope

**Built:** `postural`: whether blood pressure falls when somebody stands up; `burden`: the points of the medicines somebody takes, added up from the caller's table.

**Not built:** any fall in pressure that matters or time to stand, any table of medicines and points, which medicine to stop, falls risk scores, delirium, memory, pressure sores, care plans, how much somebody can do and shares of deficits (the gerontology module holds them); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| GRT-1 | A fall in pressure is told when any reading after standing up is lower than the one lying down by the caller's amount, the upper or the lower figure. Compare each decimal fall before rounding. Equality counts for either figure. An unusable comparison prevents NoFallSeen and cannot hide a known fall. The reading reported is the first in time that shows the fall. |
| GRT-2 | No fall is said only when every reading can be right and one was taken after the caller's least time of standing. Somebody who could not stand, or whom nobody asked to, is Unknown. |
| GRT-3 | The reading lying down comes before standing up, within the caller's time. |
| GRT-4 | The points of each medicine are added up from the caller's table. One that the table does not hold is listed, and is never nought; the table says nought for those that have none. A medicine that is listed twice counts once, and one that the table holds twice has the higher points. |
| GRT-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| GRT-OQ-1 | Which fall in pressure matters, how long must somebody lie and then stand, and what if they cannot? | geriatrician |
| GRT-OQ-2 | Which table of medicines and points does a site use, may it be used under its licence, and from how many points should somebody look? | geriatrician, pharmacist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
