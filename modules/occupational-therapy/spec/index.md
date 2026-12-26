# Occupational therapy — Living Specification

> Source of truth for this module. The crate's own [spec](../occupational-therapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

People go home to a bed that was ordered and never came, or to a hoist that nobody showed their family how to use, and a splint left on too long makes a sore that nobody sees because it is under the splint. This module holds both rules: a home is ready only when somebody saw each thing there and showed how it is used, and a splint may stay on only while somebody has looked at the skin in time.

## Scope

**Built:** `equipment`: whether everything that somebody needs at home is there, and whoever will use it was shown how; `splint`: whether a splint may stay on, by its time and by the looks at the skin.

**Not built:** any list of what somebody needs, how long a splint may be worn, how to assess a home or what somebody can do (the gerontology module compares that with a baseline), when somebody may leave hospital (the patient flow module holds the criteria), ordering and returning equipment, work and driving; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| OCT-1 | A home is Ready only when a named person saw each thing there and whoever will use it was shown how. Ordered is not there. |
| OCT-2 | What nobody looked at is listed. Nothing being needed has to be said by a named person. |
| OCT-3 | A splint may stay on until its longest time or the next look at the skin, whichever comes first. |
| OCT-4 | A mark that was seen since it was put on takes it off, whatever a later look or the rule says. A look that nobody wrote anything about is no look. |
| OCT-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| OCT-OQ-1 | Who may say that a home is ready, and may somebody go home with one thing still to come? | occupational therapist |
| OCT-OQ-2 | How long may each kind of splint be worn, and how often does the skin have to be looked at, in somebody who cannot feel it? | occupational therapist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
