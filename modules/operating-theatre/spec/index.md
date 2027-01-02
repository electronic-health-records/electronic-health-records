# Operating theatre — Living Specification

> Source of truth for this module. The crate's own [spec](../theatre-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A checklist that can be ticked by leaving it blank is worse than none. This module starts with two rules that need no database: a checklist phase that cannot proceed with an item unanswered, and a count reconciliation that never reads "not counted" as correct.

## Scope

**Built:** the safety crate (`checklist`, `count`).

**Not built:** any checklist content (the WHO Surgical Safety Checklist items were not read and are not built in), scheduling (see patient administration, OT-OQ-1), a theatre list, consent, implants, storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or chart is data the caller supplies with its source (and, where a chart is concerned, the name of whoever reviewed it). The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No checklist item, phase or counting rule is built in or was read. The caller supplies each phase's items.

## Requirements

| Id | Requirement |
|---|---|
| OT-1 | An item nobody answered, or answered "not applicable" or "not done" with a blank reason, or one that says nothing (`-`, `N/A`, `unknown`), is unrecorded, never done; this holds for input that arrives through serde. |
| OT-2 | A phase may proceed only when it has items and every one is done or not applicable with a reason; one item not done stops it. |
| OT-3 | A count not made at the close is NotCounted, never Correct; a count that overflows is Invalid. |
| OT-4 | A set of counts is all correct only when it is not empty and every count is correct. |
| OT-5 | No checklist content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| OT-OQ-1 | Does theatre scheduling live here or in patient administration (OQ-PA1)? | maintainer |
| OT-OQ-2 | Which checklist does a site use, and who may answer an item? | clinical safety officer |
| OT-OQ-3 | Which items are counted, when, and what is the rule for a count that is wrong? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): four hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
