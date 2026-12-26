# Acupuncture — Living Specification

> Source of truth for this module. The crate's own [spec](../acupuncture-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

The harm that acupuncture does is mostly plain: a needle left in when the person gets up, and a needle put where this person should not have one. Both happen when nobody counted or nobody asked. This module holds both rules: all out is said only when the count agrees at every place, and nothing against a plan is said only when every condition in the table was asked about. It says nothing about whether acupuncture works.

## Scope

**Built:** `needles`: whether as many needles came out as went in, at every place; `avoid`: whether a planned point or technique is one to leave alone for this person, by the caller's table.

**Not built:** any point, condition or table, how deep a needle goes, whether acupuncture helps and for what, needles that are used once and thrown away, current through needles beyond a row in the table, fainting, bleeding and a lung that collapses; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| ACU-1 | Every place is counted by itself. Fewer out than in is StillIn: one too many at another place does not make up for it. |
| ACU-2 | A place that nobody counted, or where more came out than went in, is not known, and the answer is never AllOut. |
| ACU-3 | A planned point is to be left alone when the person has the condition of a row in the caller's table. Of two answers about one condition, yes counts. |
| ACU-4 | Nothing against the plan is said only when every condition of the table was asked about. A table with a row about a condition that nobody is asked about is not used. |
| ACU-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| ACU-OQ-1 | Which conditions have to be asked about, and which points or techniques are to be left alone with each, by which source? | medical acupuncturist |
| ACU-OQ-2 | Where should the count be written, and who checks it? | medical acupuncturist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
