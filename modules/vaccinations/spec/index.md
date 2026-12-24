# Vaccinations — Living Specification

> Source of truth for this module. The crate's own [spec](../vaccination-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A vaccination goes wrong when a gap in what is known is read as an answer: a dose nobody recorded, a question nobody asked, a vial whose cold chain nobody wrote down, a batch left blank. This module starts with the rules that need no database, and each says "unknown" when it does not know.

## Scope

**Built:** the safety crate: `schedule` (which doses count, and the next one), `screen` (the questions before a dose), `vial` (may this vial be used) and `trace` (who had a withdrawn batch).

**Not built:** any vaccine, schedule, interval, question or limit (the caller supplies each with its source), the spacing between different courses (two live vaccines, say), a vaccination record or its storage, appointments and invitations, stock, consent, adverse events, codes for vaccines, reporting to a registry, a service, a UI. The record itself still stores no immunisations (RC-5 in the root backlog).

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or rule is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No schedule, interval, contraindication or vial limit is built in or was read. National schedules differ and change, and a clinician must choose and review one (VX-OQ-1). That the interval runs from the last dose given, whether or not it counted, is a cautious choice of ours and not taken from guidance (VX-OQ-2). The tests use invented courses and numbers.

## Requirements

| Id | Requirement |
|---|---|
| VX-1 | A history nobody looked at, a dose with no date, a given dose that does not say what it was, a dose before birth or after today, or an unknown date of birth is Unknown: never due, and never complete. |
| VX-2 | A dose too early, too late, too soon after the one before, on the same day as another, beyond the last, or only reported (unless the schedule counts those) is listed with its reason and does not count. An entry that says a dose was not given never counts, and is told. |
| VX-3 | A missing dose past the latest age is never offered. The interval runs from the last dose given, whether or not it counted. A schedule that names no source, or whose days make no sense, is Unknown. |
| VX-4 | A question with no answer, or "not sure", is unanswered, never "no"; so is a list with no questions; an answer to a question not on the list is not ignored. A reason to stop shows whatever is missing. |
| VX-5 | A vial that has expired, was open too long, lost its cold chain or is of a withdrawn batch is not to be used. Anything not recorded, or a withdrawn list nobody checked, is Unknown, never usable. |
| VX-6 | In a recall, a dose with no batch or no product recorded, or with the batch and another product, cannot be ruled out, and is listed. A matching dose with no person is counted. |
| VX-7 | No clinical knowledge is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| VX-OQ-1 | Which national schedule comes first, in which country, and who reviews it and its changes? | clinician, maintainer |
| VX-OQ-2 | From which dose does an interval run when the one before did not count, and does a reported dose count? | clinician |
| VX-OQ-3 | Which codes name a vaccine and the courses it belongs to, so that a difference in spelling does not hide a dose? | clinical safety officer |
| VX-OQ-4 | Who decides about a vial whose cold chain was broken, and how is that recorded? | pharmacist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): seven hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
