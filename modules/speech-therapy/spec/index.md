# Speech therapy — Living Specification

> Source of truth for this module. The crate's own [spec](../speech-therapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Somebody who coughs on water can choke on dinner, and after a stroke a person can say "yes" and mean "no". Both are taken for granted when nothing seems wrong: one good sip while half asleep, or a nod to a question that anybody would nod to. This module holds both rules: no sign of trouble is said only after enough tries that somebody watched, and a yes and a no are relied on only when questions of both kinds were answered rightly not long ago.

## Scope

**Built:** `trial`: what a trial of swallowing showed; `yes_no`: whether somebody's yes and no can be relied on, from questions whose answers everybody knows.

**Not built:** any number of tries or of questions, which signs count, what somebody may eat and drink (the nutrition module holds what may be served), an examination with a camera or an X-ray, aids for speaking, voice and stammering, whether somebody can decide something; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| SPT-1 | Any sign of trouble that somebody saw is told, whatever is wrong with the trial. |
| SPT-2 | No sign is said only when a named person watched at least the caller's number of tries by somebody who was awake and sitting up. The answer says no sign was *seen*, and never that it is safe. |
| SPT-3 | A yes and a no are relied on only when every question was answered rightly, with enough of both kinds: somebody who says yes to everything is not relied on. One wrong answer is No, and one with no answer is Unknown. |
| SPT-4 | The check of yes and no lasts for the caller's time and no longer. |
| SPT-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| SPT-OQ-1 | How many tries of what, and which signs, does a site's own trial of swallowing ask for, and who may do it? | speech and language therapist |
| SPT-OQ-2 | How many questions of each kind are enough, and how long do the answers hold after a stroke? | speech and language therapist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
