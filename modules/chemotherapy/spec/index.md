# Chemotherapy — Living Specification

> Source of truth for this module. The crate's own [spec](../chemotherapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A dose of chemotherapy is worked out from the size of the person, so an old weight or a slipped decimal point makes a wrong dose that looks like any other; and some of these medicines, safe in a vein, kill when they are given into the spine. This module holds both rules: an order agrees only with a dose worked out from a measure taken lately, and a way of giving that the table does not list is never allowed.

## Scope

**Built:** `dose`: an ordered dose compared with the one worked out from the person's weight or body surface; `route`: whether a medicine may be given this way, by the caller's table.

**Not built:** any medicine, dose, ceiling, tolerance or way of giving, the body surface itself (there are several formulas, and the caller gives the result), whether a cycle may start and what somebody has had in a lifetime (the oncology module holds them), blood counts, medicines against sickness, leaks from a vein, waste and spills; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| CHM-1 | An order is compared with the dose for one unit times the measure, lowered by what somebody lowered it for a reason, and never more than the protocol's most, worked as the decimals are written so that an order on the tolerance is on it. TooHigh and TooLow are told with the dose worked out. |
| CHM-2 | A weight or body surface older than the caller's time, or none, is Unknown. |
| CHM-3 | A dose that was lowered with no reason is Unknown. |
| CHM-4 | A way of giving that the caller's table does not list for a medicine is Never. When the table holds a medicine twice, both rows have to list it. A medicine that the table does not hold is Unknown, and never Listed. |
| CHM-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| CHM-OQ-1 | Which formula for body surface, which ceilings and what tolerance does a site use? | oncologist and oncology pharmacist |
| CHM-OQ-2 | Which medicines may be given into the spine, and who has to check that at the bedside? | oncologist and oncology pharmacist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
