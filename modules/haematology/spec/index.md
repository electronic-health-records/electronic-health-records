# Haematology — Living Specification

> Source of truth for this module. The crate's own [spec](../haematology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Giving the wrong blood kills quickly, and it nearly always begins with a sample taken from somebody else or a check that was skipped. This module holds both rules: one sample never confirms a blood group, and a unit has nothing against it only when each thing that is checked at the bedside is known and right.

## Scope

**Built:** `group`: whether a blood group is confirmed by samples taken apart; `unit`: everything against giving one unit to one patient now.

**Not built:** any table of which groups may be given to whom, crossmatching, antibodies, clotting and its medicines, counts and films, stock, haemovigilance reports, laboratory interfaces; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| HAE-1 | A group is confirmed only when two samples of the patient, taken apart as the caller asks, give the same group and none gives another. Capitals and extra spaces do not make two people of one name, or two samples of one identifier. Any difference is a conflict, however many agree. |
| HAE-2 | A sample that names another patient, or has no group, confirms nothing and is told. A word for nothing, such as "unknown", names no patient, sample, group or person who took it. |
| HAE-3 | A unit has nothing against it only when the wristband was read and is the patient's, the group is confirmed and allowed by the caller's table, the unit is reserved for the patient, in date, and has each property the patient needs. The same word for nobody on both, such as "unknown", is not a match. |
| HAE-4 | What the patient needs must have been established. "Nobody asked" is against giving it, and is not "nothing special". |
| HAE-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| HAE-OQ-1 | How far apart must two samples be taken, and by two people? | clinical safety officer |
| HAE-OQ-2 | Which table of groups does a site use, for each blood product, and what is the rule in an emergency before a group is confirmed? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): four hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
