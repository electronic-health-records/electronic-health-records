# Kinesiology — Living Specification

> Source of truth for this module. The crate's own [spec](../kinesiology-measures-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A joint that hurt too much to test is easily written down as nothing found, and an exercise that is right for most people can undo an operation. This module holds both rules: two sides are compared only when both were measured in the same way, and a restriction holds until a named person lifts it, whatever its review date.

## Scope

**Built:** `joint`: the movement of a joint compared with the other side; `restriction`: whether an exercise goes against a restriction that is still in force.

**Not built:** any normal range or difference that matters, walking and balance, strength, posture, falls risk, exercise programmes, load and dose of exercise, motion capture; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| KIN-1 | Two sides are compared only when the joint, the movement and the way of moving it are the same, the sides are named and differ, and both were measured within the time the caller allows. Compare the absolute decimal difference before rounding. Equality with the limit counts in either order. An unusable difference is Unknown. |
| KIN-2 | A joint that could not be tested, or an angle that cannot be, is Unknown, never "alike". |
| KIN-3 | A restriction holds until a named person lifts it, not before it began. A review date that has passed does not lift it, and is on a list of its own. |
| KIN-4 | Restrictions that nobody recorded, an exercise that does not say how it moves, and a restriction that names no movement are Unknown, unless one that is known is against the exercise. |
| KIN-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| KIN-OQ-1 | Which difference between two sides matters, for each joint? | physiotherapist |
| KIN-OQ-2 | Which names are used for joints and movements, so that a difference in spelling does not hide a restriction? | physiotherapist, clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
