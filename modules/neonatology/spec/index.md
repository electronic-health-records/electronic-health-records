# Neonatology — Living Specification

> Source of truth for this module. The crate's own [spec](../neonatology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A baby born early who is judged by the days since birth looks behind, and a result that is safe on the third day can be dangerous on the first. This module holds both rules: an age is corrected only when the length of the pregnancy is known, and a limit is chosen by the hour, for every hour at which the baby may have been born.

## Scope

**Built:** `age`: the age of a baby born early; `hourly`: a limit that depends on the age in hours.

**Not built:** any limit, chart or table, how long an age is corrected for, treatment of jaundice, breathing support, feeding, infection, resuscitation, scoring of observations (the maternity and neonatal module does it), doses (the paediatrics module holds their rules); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| NEO-1 | An age is corrected by the days that the pregnancy fell short of the caller's full term, and only until the age that the caller says. It may be less than nothing. |
| NEO-2 | A length of pregnancy that nobody knows, or outside what the caller says can be, is Unknown, never full term. |
| NEO-3 | A result is compared with the limit for the age in hours at which the sample was taken, not at which somebody looks. |
| NEO-4 | When only a range is known for the birth, the result is above only if it is at every limit that may hold, and below only if it is below them all. |
| NEO-5 | A table with no source, a gap, an overlap or a limit that cannot be is not used, and an age outside it is Unknown. |
| NEO-6 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| NEO-OQ-1 | From which length of pregnancy, and until which age, is an age corrected? | neonatologist |
| NEO-OQ-2 | Which tables does the site use, and how does it choose one for a baby born early or ill? | neonatologist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
