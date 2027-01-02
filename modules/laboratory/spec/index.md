# Laboratory — Living Specification

> Source of truth for this module. The crate's own [spec](../laboratory-results-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A result is only as safe as the answer to "is it normal?". This module starts with two rules that need no database: a flag for a result against a reference range, and a delta check against an earlier result. Both say "unknown" when they do not know; neither ever reads a missing value, a different unit or a missing range as normal.

## Scope

**Built:** the results crate (`interpret`: Normal, Low, High, CriticalLow, CriticalHigh or Unknown; `delta`: Within, Exceeded or NotComparable).

**Not built:** storage, orders, specimens, an analyser interface, HL7 v2 ORU, FHIR DiagnosticReport, units conversion, a service, a UI, reference ranges of any kind.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or chart is data the caller supplies with its source (and, where a chart is concerned, the name of whoever reviewed it). The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No reference range, critical limit or delta rule is built in or was read: the caller supplies each with its source. The tests use invented numbers for an invented analyte.

## Requirements

| Id | Requirement |
|---|---|
| LAB-1 | A missing or non-finite value, different unit, absent range or invalid limits give Unknown. Normal requires both ordinary limits. A range with a field it does not have (a misspelt limit) is not read. |
| LAB-2 | Critical limits include equality and take priority. Crossing a supplied ordinary limit gives Low or High. Otherwise a value within both ordinary limits, including equality, is Normal. With either limit missing it is Unknown. |
| LAB-3 | Nothing is converted between units. |
| LAB-4 | A delta check with a different unit, a prior not before the current, a prior outside the window or a number that is not a number is NotComparable, never Within. |
| LAB-5 | No clinical range or rule is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| LAB-OQ-1 | Is a value exactly at a critical limit Critical (the crate: yes, the alarming side)? Should a range depend on age and sex, and who supplies it? | clinical safety officer |
| LAB-OQ-2 | Who converts units, and where, so that nothing is converted silently? | clinician |
| LAB-OQ-3 | Which source of ranges and delta rules does a site use, and who reviews it? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): four hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
