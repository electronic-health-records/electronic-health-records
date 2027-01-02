# Virology — Living Specification

> Source of truth for this module. The crate's own [spec](../virology-results-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

"Not detected" is the most misread result in virology. Taken a few days after contact it rules nothing out, and a viral load under what the test can measure is not zero. This module holds both rules: a negative counts only after the window the caller supplies, and a load outside what a test can measure is compared only as far as it can be.

## Scope

**Built:** `detection`: what a test for a virus says, by the last contact and the window; `load`: the change between two viral loads, with results outside what the test can measure.

**Not built:** any window or cut-off, serology and immunity, resistance, outbreak tracing, notification of the authorities, laboratory interfaces; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| VIR-1 | A negative says "not found" only when its control passed and it was taken at least the window after the last contact, or somebody established that there was no contact. |
| VIR-2 | A negative taken sooner is "too soon", with the first time at which another would count. An invalid, unclear or missing result, or one whose control did not pass, is Unknown. |
| VIR-3 | A load under or over what a test can measure is not a number. It is compared only when the answer holds for every value it may have. |
| VIR-4 | Loads by two tests or in two units are not compared, nor are loads whose unit or test is not named. |
| VIR-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| VIR-OQ-1 | Which window counts for which virus and which test, and who keeps it up to date? | clinical safety officer |
| VIR-OQ-2 | What change in viral load matters, and for which virus? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
