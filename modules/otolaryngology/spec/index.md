# Otolaryngology — Living Specification

> Source of truth for this module. The crate's own [spec](../otolaryngology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Somebody who breathes only through an opening in the neck gets no air from a mask on the face, and an ear that answers to no sound has no number to write down. This module holds both rules: an opening that is the only way stays so in the record until a person sorts out what contradicts it, and silence at the loudest sound is a loss, not a blank.

## Scope

**Built:** `airway`: the way somebody breathes; `hearing`: hearing compared with last time.

**Not built:** any treatment of an airway, the size and care of tubes, any loss that matters, causes of hearing loss, hearing aids and implants, balance, swallowing, screening of newborns; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| OTO-1 | An opening that is the only way to breathe is told whenever a named person recorded it, whatever is recorded later. A later entry that says otherwise is told as a conflict beside it. An "only way" recorded by nobody named, with no named one, makes the answer Unknown. |
| OTO-2 | Otherwise the latest entry by a named person counts; two of one moment that differ, and none, are Unknown. |
| OTO-3 | Hearing is compared at the pitches that the caller names, between two tests of one ear made in the same way. No answer to the loudest sound tried is worse than that sound. |
| OTO-4 | A pitch that was not tested, or tested twice, never counts as no loss. |
| OTO-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| OTO-OQ-1 | Who may record that the opening in the neck is the only way, and who may put a wrong entry right? | ear, nose and throat surgeon, clinical safety officer |
| OTO-OQ-2 | Which loss, at how many pitches, matters? | audiologist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
