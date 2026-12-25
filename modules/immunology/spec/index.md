# Immunology — Living Specification

> Source of truth for this module. The crate's own [spec](../immunology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

An allergy label that quietly disappears can kill, and a treatment that ended weeks ago can still leave somebody unable to fight an infection or a live vaccine. This module holds both rules: a label stands until a named person removes it with grounds, and stands again after a new reaction, and a treatment goes on counting for as long as the caller's table says.

## Scope

**Built:** `label`: whether an allergy label still stands; `weakened`: whether treatment, now or not long ago, weakens somebody's defences.

**Not built:** any list of medicines or how long they last, which vaccines are live, illnesses that weaken the defences, allergy tests and challenges, cross-reactions (the pharmacy module takes them), transplants, antibody levels; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| IMM-1 | An allergy label stands until a named person removes it with grounds. A removal dated after now does not count. |
| IMM-2 | A removed label stands again when a reaction is recorded at that time or later, or at a time nobody knows. |
| IMM-3 | A treatment weakens the defences while it is taken, and after it for as long as the caller's table says. An end that is after now is not an end. |
| IMM-4 | Treatments nobody asked about, one that is not in the table and an end that nobody knows are Unknown, unless another treatment is known to weaken. The answer names only treatment, never illness. |
| IMM-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| IMM-OQ-1 | Which grounds are enough to remove an allergy label, and who may do it? | allergist |
| IMM-OQ-2 | Which treatments weaken the defences, and for how long after they end? | immunologist, pharmacist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
