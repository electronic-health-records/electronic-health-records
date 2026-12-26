# Nephrology — Living Specification

> Source of truth for this module. The crate's own [spec](../nephrology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Kidneys fail without a sound. A result that looks ordinary can be twice what is usual for that person, and somebody whose dialysis was cut short or missed looks well until they are not. This module holds both rules: a rise is told against the person's own earlier results or not at all, and only a whole session counts as dialysis.

## Scope

**Built:** `rise`: whether a kidney marker has risen from the patient's own usual value, by the caller's stages; `dialysis`: when the last whole session was, and whether the next is overdue.

**Not built:** any stage, limit or gap, estimated filtration, urine output, potassium and other salts, fluid to take off, access for dialysis, transplants, doses in kidney disease (the pharmacy module takes a limit); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| NEP-1 | A rise is told only against the patient's own earlier result, in the same unit and within the time the caller allows. With none it is Unknown, never "no rise". |
| NEP-2 | The usual value is the lowest of those earlier results. The highest stage that is reached is told. A latest result that is too old, and any result that cannot be used, is Unknown. Compare the latest value with the decimal product of the usual value and each multiplier. Equality reaches the stage. |
| NEP-3 | Only a whole session that somebody recorded counts as dialysis. One cut short or missed does not, and is counted beside the answer. |
| NEP-4 | With no whole session or no plan the answer is Unknown, never "in time". |
| NEP-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| NEP-OQ-1 | Which stages, and how far back may the usual value be looked for? | nephrologist |
| NEP-OQ-2 | How long may somebody go without a whole session, and who is told when that time is over? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
