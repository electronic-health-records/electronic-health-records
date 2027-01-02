# Task management and handover — Living Specification

> Source of truth for this module. The crate's own [spec](../ward-tasks-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A ward runs on tasks and handovers, and both fail quietly: a task with no due time looks on time, and a handover nobody acknowledged looks done. This module starts with the rules that need no database: a task workflow that is validated before use (states with a category, one initial state, work-in-progress limits, a reason for waiting), a due state that admits when it does not know, and a handover that is complete only when the named incoming person has acknowledged every item. The ideas come from the project-portfolio-management service next door in the author's repositories (workflow categories, work-in-progress limits, overdue counts that are unknown rather than zero, a blocked reason).

## Scope

**Built:** the tasks crate (`workflow`: validation and checked moves; `due`: the deadline state and an overdue count that says how many more could be; `handover`: acknowledgement and urgent items past a deadline).

**Not built:** storage, a task list or handover screen, a service, a UI, assignment and rota rules, notifications, links to the patient record, any clinical task type or handover content.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or chart is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None clinical.** No workflow, deadline, handover item or response time is built in: a site supplies each. The workflow ideas were read from the project-portfolio-management specification (`spec/05-domain-model.md`, `spec/06-functional-requirements.md`, `spec/time-based-analysis.md`), which is the author's own project and not a clinical source. No handover standard (such as SBAR) was read. The tests use invented states and names.

## Requirements

| Id | Requirement |
|---|---|
| TM-1 | A workflow with no states, a repeated key, other than one initial state, no done state, a limit of zero, a terminal state that is not done, a move to a missing state, out of a terminal state or back into the initial state, or a state nobody can reach, is refused, and every move in it is refused. |
| TM-2 | A move the workflow does not list, to an unknown state, or into a state at its limit is refused and changes nothing; a move into a waiting state needs a non-blank reason. |
| TM-3 | A task with no due time is NoDueTime, never on time; the overdue count says how many more could be overdue. |
| TM-4 | A task due exactly now is not overdue; one second later it is. |
| TM-5 | A handover requires distinct named people (names that differ only in capitals are one) and a handover time no later than now. Only acknowledgements by the incoming person from handover through now, including both endpoints, count. Completion requires every item acknowledged or a declared empty list. A word for nothing (`unknown`, `N/A`, a lone sign) names nobody, as giver, receiver or acknowledger. |
| TM-6 | An urgent item not acknowledged after the deadline is counted on its own. |
| TM-7 | No workflow or handover content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| TM-OQ-1 | Which handover structure does a site use, and what must an item contain? | clinical safety officer |
| TM-OQ-2 | How long may an urgent item stay unacknowledged, and who is told when it does? | clinician |
| TM-OQ-3 | Who may acknowledge on behalf of the named incoming person (a colleague covering a break)? | clinical safety officer |
| TM-OQ-4 | Do tasks live here or in the record's orders (EH-4)? | maintainer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): six hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
