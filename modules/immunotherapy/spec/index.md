# Immunotherapy — Living Specification

> Source of truth for this module. The crate's own [spec](../immunotherapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Immunotherapy can turn the body against itself months after the last dose, when nobody thinks of it any more and the symptom is treated as an infection; and an injection against an allergy can set off a severe reaction just after the person has gone home. This module holds both rules: a symptom long after the last dose may still be due to it, and nobody may leave until the whole wait is over and somebody has looked.

## Scope

**Built:** `late`: whether a new symptom can come from immunotherapy that somebody had, perhaps months ago; `stay`: whether somebody may leave after an injection that can set off a severe reaction.

**Not built:** any time after a dose, any length of the wait, which symptoms, how bad a side effect is and how to treat it, blood tests before a dose, who should have immunotherapy, treatments made from the person's own cells, treatment that weakens somebody's defences and allergy labels (the immunology module holds them); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| IMT-1 | A symptom that began between the first dose and the end of the caller's time after the last one MayBeDue. |
| IMT-2 | Nobody having asked whether they had immunotherapy, or a time that nobody knows, is Unknown, unless what is known settles it (a symptom within the time of the first dose may be due, whenever the last was). Never having had any has to be said by a named person. |
| IMT-3 | Somebody may leave only after the caller's whole time since the last injection, and when a named person looked after it and saw no reaction. |
| IMT-4 | A reaction keeps them, whatever a later look or the rule says: somebody has to decide. This holds for a reaction stamped later than now. |
| IMT-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| IMT-OQ-1 | How long after the last dose of which treatment can a symptom still come from it? | oncologist, and allergist for injections against allergy |
| IMT-OQ-2 | How long do people wait after an injection, and when may somebody leave who had a small reaction at the place of the injection? | oncologist, and allergist for injections against allergy |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
