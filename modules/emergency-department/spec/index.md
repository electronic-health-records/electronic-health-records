# Emergency department — Living Specification

> Source of truth for this module. The crate's own [spec](../emergency-flow-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

In an emergency department the patient nobody has looked at is the one at risk. This module starts with two rules that need no database: a time-to-treatment clock that says "unknown" when it cannot start, and a tracking-board order that never puts an untriaged patient last.

## Scope

**Built:** the flow crate (`clock`, `board`).

**Not built:** triage itself (no Manchester or ESI table is built in or was read), a tracking board screen, storage, a service, a UI, a patient identity link.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or chart is data the caller supplies with its source (and, where a chart is concerned, the name of whoever reviewed it). The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No triage table or target time is built in or was read. A site supplies the targets and the meaning of the priority numbers, with their source. The tests use invented numbers.

## Requirements

| Id | Requirement |
|---|---|
| ED-1 | A clock with no arrival time, a target of zero, times out of order, a treatment after now or times that overflow is Unknown, never Met. |
| ED-2 | Treatment at the target second is Met; one second later is MetLate; a running clock is Breached only after the target second. |
| ED-3 | An untriaged patient is shown first, longest waiting first, never last. |
| ED-4 | The board order does not depend on the order of the input. |
| ED-5 | No triage table or target is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| ED-OQ-1 | Which triage system does a site use, and who owns the meaning of its priority numbers and its target times? | clinical safety officer |
| ED-OQ-2 | Where does a board show a patient whose triage is overdue, and who is told? | clinician |
| ED-OQ-3 | Does a re-triage restart a clock? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): four hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
