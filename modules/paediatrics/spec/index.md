# Paediatrics — Living Specification

> Source of truth for this module. The crate's own [spec](../paediatrics-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A child's doses depend on weight and a child's normal ranges depend on age, so a missing or old weight, or a wrong age band, is a direct route to harm. This module starts with three rules that need no database: a weight-based dose with a ceiling that refuses a missing or old weight, a new weight compared with the last one, and the choice of a chart by age that never guesses. It also names the gap in the intensive care unit module, which is adult only.

## Scope

**Built:** the safety crate (`dose`, `select`, `weight`).

**Not built:** any rate, ceiling or age range (the caller supplies each with its source), a paediatric early-warning chart, growth charts, storage, a service, a UI, a link to the intensive care module (ICU-5, H-009).

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or chart is data the caller supplies with its source (and, where a chart is concerned, the name of whoever reviewed it). The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No dose rate, ceiling or paediatric chart is built in or was read. The tests use invented numbers.

## Requirements

| Id | Requirement |
|---|---|
| PED-1 | A weight that is missing, not a usable number, in the future or older than the limit gives Unknown, never a dose. |
| PED-2 | A dose over the ceiling is cut to it and says so; a dose exactly at the ceiling is not capped. |
| PED-3 | A rule with no source, or only a word for nothing (`N/A`, `unknown`), or a number that is not usable is refused. Limits are compared as the decimals are written. |
| PED-4 | An age with no chart, or with two charts, gives no choice; the upper limit of an age range is exclusive. |
| PED-5 | No clinical number is built in. |
| PED-6 | A new weight that is more than the caller's number of times the last one, or the other way round, is out of line. With no last weight, or one that is too old, it is Unknown, never in line. |
| PED-7 | A weight that is out of line with the last one gives no dose until somebody weighs again. With nothing to compare it with there is a dose, and it says that the weight was not compared. |

## Open questions

| Id | Question | Who |
|---|---|---|
| PED-OQ-1 | How old may a weight be for a dose, and does it differ for a newborn? | clinical safety officer |
| PED-OQ-2 | Does a dose use actual weight, ideal weight or a body surface area, and who decides? | clinician |
| PED-OQ-3 | How are premature babies' ages corrected, and where is that rule kept? | clinician |
| PED-OQ-4 | How far may a new weight be from the last one before the child is weighed again, and over what time? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): six hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
