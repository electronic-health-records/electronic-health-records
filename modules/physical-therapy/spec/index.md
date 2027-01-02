# Physical therapy — Living Specification

> Source of truth for this module. The crate's own [spec](../physical-therapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Treatment by hand or exercise can harm somebody whose pain comes from a break, an infection or pressure on a nerve, and somebody can fall because the help that was enough yesterday is not enough today. Both come from a blank that was read as fine: a warning sign that nobody asked about, or an assessment from before the fall. This module holds both rules: no warning sign is said only when every one was asked about lately, and what help somebody needs is Unknown as soon as something has happened since.

## Scope

**Built:** `warning`: whether the warning signs were asked about before treatment starts; `moving`: whether the people and the equipment that somebody needs to be moved are there.

**Not built:** any list of warning signs, how long an answer or an assessment lasts, how to assess what help somebody needs, exercises and their doses, walking aids, the movement of a joint and what is restricted (the kinesiology module holds them); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| PHT-1 | Every sign that the caller's rule names has to have been answered "no" within the rule's time. One that nobody asked about, or that the person could not answer, is listed and the answer is Unknown. A "no" given before or at the moment the person could not answer no longer counts. |
| PHT-2 | A "yes" stops treatment until a later "no", however old it is and whatever else is not known. This holds for a "yes" stamped later than now. |
| PHT-3 | The help that somebody needs is known only from an assessment that a named person made within the caller's time, with nothing having happened since. Otherwise it is Unknown. |
| PHT-4 | People and equipment that are short are told by number and by name. |
| PHT-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| PHT-OQ-1 | Which warning signs have to be asked about for which complaint, and how long does a "no" last? | physiotherapist |
| PHT-OQ-2 | What makes an assessment of moving somebody out of date, beside a fall and an operation? | physiotherapist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
