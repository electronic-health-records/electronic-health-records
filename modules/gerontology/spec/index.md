# Gerontology — Living Specification

> Source of truth for this module. The crate's own [spec](../gerontology-assessment-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

An older person is often assessed in part, and "as before" is often written by somebody who never knew before. This module holds two rules: a share of deficits always says how much of it was never asked, and a change in what somebody can do needs a known baseline. "No decline" is said only when each activity is known both then and now.

## Scope

**Built:** `deficits`: a share of deficits with the lowest and the highest it can be; `function`: the change in each activity from a baseline.

**Not built:** any list of deficits or activities, categories such as frail, falls, delirium, medicines review, care plans, carers; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| GER-1 | A deficit is a number from 0 to 1. The share is over the items that were answered, and always comes with the lowest and the highest it can be if the rest were known. |
| GER-2 | With fewer answers than the caller asks for, or an answer out of range, there is no share. |
| GER-3 | A change in an activity needs a level then and a level now, both on the caller's scale. Otherwise it is Unknown, never "the same". |
| GER-4 | Nothing is known to have declined, and nothing known not to have, unless each activity is known both times. |
| GER-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| GER-OQ-1 | Which list of deficits and which scale of activities does a site use, and are they licensed for it? | clinician |
| GER-OQ-2 | What share, if any, means that somebody should be seen? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): two hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
