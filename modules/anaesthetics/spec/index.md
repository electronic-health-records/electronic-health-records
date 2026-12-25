# Anaesthetics — Living Specification

> Source of truth for this module. The crate's own [spec](../anaesthetics-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Two things go wrong because nobody has the whole answer. Somebody "has fasted" because nobody asked about the tea, and a surgeon and an anaesthetist each give a safe dose of local anaesthetic that together is not. This module holds both rules: a kind of food or drink that nobody asked about is Unknown, and one total counts what everyone gave.

## Scope

**Built:** `fasting`: whether the least time without each kind of food and drink has passed; `total`: a local anaesthetic added up over everyone who gave it, against the most that a person of that weight may have.

**Not built:** any kind of food or drink, time, medicine or limit, whether to go ahead in an emergency, how two different local anaesthetics add up, a difficult airway (the otolaryngology module says who has an altered one), earlier reactions, monitoring, recovery, the theatre checklist and counts (the operating theatre module holds them); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| ANA-1 | Each kind of food and drink in the caller's rule needs an answer. One that nobody asked about, one with no time, one with a time after now and one that the rule does not name are Unknown, and are listed. |
| ANA-2 | A kind that is known to be too recent is told whatever else is unknown. The end of the wait is given only when every kind is known. |
| ANA-3 | What everyone gave within the caller's time counts in one total, together with the next dose. A dose with no time, or with one after now, counts. |
| ANA-4 | A dose with no usable amount, a medicine other than the one in the rule, a weight that nobody knows and a list that nobody made are Unknown, unless what is known is already over the most. |
| ANA-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| ANA-OQ-1 | Which kinds of food and drink are there, how long before an anaesthetic must each stop, and for whom do other times hold? | anaesthetist |
| ANA-OQ-2 | What is the most of each local anaesthetic, how long does a dose count, and how do two different ones add up? | anaesthetist, pharmacist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
