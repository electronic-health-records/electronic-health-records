# Patient flow — Living Specification

> Source of truth for this module. The crate's own [spec](../patient-flow-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A bed board is only as good as its last update. This module starts with the rules that need no database: a bed is available only when it is known to be free, recently; a census gives occupancy as a range when some beds are not known; a shortfall of beds is a range for the same reason; and a patient is ready for discharge only when every criterion is recorded, with the wait unknown rather than zero when the time was not recorded.

## Scope

**Built:** the flow crate (`bed`: availability; `census`: counts, occupancy range and shortfall; `discharge`: readiness and wait).

**Not built:** storage, a bed board or discharge screen, a service, a UI, admission and transfer events, ward and speciality rules, infection isolation rules, links to patient administration or the record, any criteria or age limit as clinical content.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or chart is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None clinical.** No discharge criterion or age limit is built in: a site supplies them. No national discharge or bed-management standard was read. The tests use invented criteria.

## Requirements

| Id | Requirement |
|---|---|
| PF-1 | A bed is available only when its status is Free and was confirmed within the age limit; an unknown status, no time, a time in the future, a stale time or a negative limit is Unknown, never available. |
| PF-2 | Occupied, cleaning and blocked beds are not available, whatever a blocked reason says. |
| PF-3 | Occupancy is a range in basis points (low counts unknown beds as free, high as occupied); there is none for no beds. |
| PF-4 | The shortfall of beds is a range; an unknown bed is not counted as free in the worst case. A bed listed twice by id counts once, and as unknown where its rows differ. A row with no id is a bed of its own. |
| PF-5 | A patient is ready only when there is at least one criterion and each is met or not applicable with a non-blank reason; a blank reason is unrecorded, even through serde. |
| PF-6 | The wait for discharge is unknown, never zero, when the ready time was not recorded; a ready time in the future is Unknown, and so is a leaving time in the future, never Left. |
| PF-7 | No criterion or limit is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| PF-OQ-1 | Does bed and ward management live here or in patient administration (OQ-PA1)? | maintainer |
| PF-OQ-2 | How old may a "free" status be before it is not trusted, by ward type? | clinician |
| PF-OQ-3 | Which discharge criteria does a site use, and who may mark one not applicable? | clinical safety officer |
| PF-OQ-4 | Is a bed that is being cleaned counted as out of use or as soon to be free? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): six hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
