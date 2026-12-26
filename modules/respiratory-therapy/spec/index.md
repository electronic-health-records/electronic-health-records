# Respiratory therapy — Living Specification

> Source of truth for this module. The crate's own [spec](../respiratory-therapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Too little oxygen harms everybody and too much harms some, so a saturation means nothing without the range that was prescribed for this person and what they were breathing. And a cylinder that was half full at the start is empty in the lift. This module holds both rules: a reading is Within only against a prescribed range, and a cylinder is long enough only when somebody read its gauge and its flow.

## Scope

**Built:** `target`: a saturation compared with the range prescribed for this person; `cylinder`: whether an oxygen cylinder lasts the journey, with some to spare.

**Not built:** any range, how long a reading lasts, how much time to spare, what is in a cylinder of each size, how much oxygen to give, ventilators (the intensive care unit module holds scores), breathing tests, inhalers, breathing through the neck (the otolaryngology module holds it); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| RSP-1 | A saturation is compared only with a range that a named person prescribed for this person. Without one it is Unknown, and never Within. |
| RSP-2 | Below the range is told whatever they were breathing. Above it is told apart: on added oxygen, on air, and Unknown when nobody wrote which. |
| RSP-3 | A reading counts for the caller's time and no longer. |
| RSP-4 | How long a cylinder lasts is what is in it divided by the flow. It is LongEnough only for the journey and the time to spare together, and Unknown when nobody read the gauge or the flow. |
| RSP-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| RSP-OQ-1 | Which range is prescribed for whom, and what is done before one is? | respiratory physician or physiotherapist |
| RSP-OQ-2 | How much time to spare does a site want, and how does it turn a gauge into litres for each size of cylinder? | respiratory physician or physiotherapist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
