# Maternity and neonatal — Living Specification

> Source of truth for this module. The crate's own [spec](../maternity-observations-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A woman or a newborn can deteriorate quickly and the signs are easy to miss on a chart. This module starts with the rule that needs no database: a banded early-warning chart, as data, scored from observations, that says "unknown" for a missing observation and refuses a chart that has a gap in it.

## Scope

**Built:** the observations crate (`chart`: a chart as data, `validate`, `score`).

**Not built:** any actual chart (no modified obstetric early-warning score, no neonatal score and no partogram is built in or was read), a partogram, a growth chart, storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or chart is data the caller supplies with its source (and, where a chart is concerned, the name of whoever reviewed it). The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No chart is built in. The tests use an invented chart of two invented parameters. A site loads a published chart with its source and the name of whoever reviewed it (`reviewed_by`, absent when nobody did).

## Requirements

| Id | Requirement |
|---|---|
| MAT-1 | A chart with no source, blank or repeated parameter names, missing bands, gaps, overlaps, backwards bands or uncovered ends is unusable and scores nothing. A word for nothing (`unknown`, `N/A`) names nobody and is no source. |
| MAT-2 | Missing, non-finite, wrong-unit and duplicate observations score nothing. Names match exactly. List each unmatched name once, unscored with a reason, in name order after the chart parameters. Any unscored entry withholds the total. The floor and any trigger it establishes still stand. |
| MAT-3 | A missing observation never makes a chart quiet: the trigger is Yes if the floor already triggers, No only when the total is known and below, and Unknown otherwise. |
| MAT-4 | A band includes its lower limit and excludes its upper limit. |
| MAT-5 | No chart is built in. |
| MAT-6 | The scored result names the chart that made it, its source and its reviewer, also when nothing was scored. |

## Open questions

| Id | Question | Who |
|---|---|---|
| MAT-OQ-1 | Which charts does a site use (a maternity one, a neonatal one), under what licence, and who reviews them? | clinical safety officer |
| MAT-OQ-2 | Where is the line between a woman and a newborn, and how does a chart for one reach the other's record? | clinician |
| MAT-OQ-3 | Should a chart with no reviewer be refused outright rather than scored? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): six hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
