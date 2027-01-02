# Vaccinations — Living Specification

> Source of truth for this module. The crate's own [spec](../vaccination-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A vaccination goes wrong when a gap in what is known is read as an answer: a dose nobody recorded, a question nobody asked, a vial whose cold chain nobody wrote down, a batch left blank. This module starts with the rules that need no database, and each says "unknown" when it does not know.

## Scope

**Built:** the safety crate: `schedule` (which doses count, and the next one), `screen` (the questions before a dose), `vial` (may this vial be used) `trace` (who had a withdrawn batch) and `content` (the UK's routine childhood schedule, the questions before a dose and the storage range, from the UK Health Security Agency; unreviewed).

**Not built:** any country's schedule but the UK's; children born before 2025, adults, pregnancy, travel, risk groups and the seasonal vaccines; the spacing between different courses (two live vaccines, say), a vaccination record or its storage, appointments and invitations, stock, consent, adverse events, codes for vaccines, reporting to a registry, a service, a UI. The record itself still stores no immunisations (RC-5 in the root backlog).

**Used by the record.** The record's service uses the crate as a library, by path (RC-5, H-109): it stores the vaccinations, and asks the rules where a person stands. This module knows nothing of the record, holds no patient data, and can be used without it.

**The rules hold no clinical figure.** Each range, threshold or table is data: the caller supplies it with its source, or `content` holds it. The tests of the rules use invented numbers.

## Sources, and what was not read

Read on 2026-12-24, all published by the UK Health Security Agency under the [Open Government Licence v3.0](https://www.nationalarchives.gov.uk/doc/open-government-licence/version/3/). Contains public sector information licensed under that licence.

| Document | Edition | Used for |
|---|---|---|
| [Complete routine immunisation schedule](https://www.gov.uk/government/publications/the-complete-routine-immunisation-schedule) | from 1 September 2026 | the ages |
| [Green Book chapter 11](https://www.gov.uk/government/publications/immunisation-schedule-the-green-book-chapter-11), the UK schedule | 30 March 2026 | the ages, what a child should have had by a key age, and the intervals |
| Green Book chapters on [diphtheria](https://www.gov.uk/government/publications/diphtheria-the-green-book-chapter-15), [Hib](https://www.gov.uk/government/publications/haemophilus-influenzae-type-hib-the-green-book-chapter-16), [HPV](https://www.gov.uk/government/publications/human-papillomavirus-hpv-the-green-book-chapter-18a), [measles](https://www.gov.uk/government/publications/measles-the-green-book-chapter), [meningococcal disease](https://www.gov.uk/government/publications/meningococcal-the-green-book-chapter-22), [pneumococcal disease](https://www.gov.uk/government/publications/pneumococcal-the-green-book-chapter-25), [rotavirus](https://www.gov.uk/government/publications/rotavirus-the-green-book-chapter-27b) and [varicella](https://www.gov.uk/government/publications/varicella-the-green-book-chapter) | on each in `content/uk.rs` | the doses of each course |
| [Green Book chapter 6](https://www.gov.uk/government/publications/contraindications-and-special-considerations-the-green-book-chapter-6), contraindications | August 2017 | the questions before a dose |
| [Green Book chapter 3](https://www.gov.uk/government/publications/storage-distribution-and-disposal-of-vaccines-the-green-book-chapter-3), storage | June 2013 | +2 °C to +8 °C |

- **Only the parts on dose, interval and contraindication were read**, by a machine, and no clinician checked the copying. The chapters on tetanus, pertussis, polio, hepatitis B, mumps and rubella were **not read**: their figures here are those of chapter 11, and of the chapters on diphtheria and measles for the vaccines that they share.
- **The interval after a dose that does not count** runs from the last dose given. Chapter 11 says so for the first vaccines of infancy ("repeated at least four weeks after the final dose"); for the others it is our choice (VX-OQ-2).
- **Where a rule of the source does not fit a list of doses** (two doses of MMR before 18 months, a Hib dose given late, MenB after the first birthday), the course asks for the extra dose, and its note says so.
- **How long an open vial may be used** is in no document read here: it is on the product's own leaflet.
- Guidance changes. Nothing here checks for a newer edition.

## Requirements

| Id | Requirement |
|---|---|
| VX-1 | A history nobody looked at, a dose with no date, a given dose that does not say what it was, a dose before birth or after today, or an unknown date of birth is Unknown: never due, and never complete. |
| VX-2 | A dose too early, too late, too soon after the one before, on the same day as another, beyond the last, or only reported (unless the schedule counts those) is listed with its reason and does not count. An entry that says a dose was not given never counts, and is told. |
| VX-3 | A missing dose past the latest age is never offered. The interval runs from the last dose given, whether or not it counted. A schedule that names no source, or whose days make no sense, is Unknown. A word for nothing (`unknown`, `N/A`) names nobody and is no source. |
| VX-4 | A question with no answer, or "not sure", is unanswered, never "no"; so is a list with no questions; an answer to a question not on the list is not ignored. A reason to stop shows whatever is missing. |
| VX-5 | A vial that has expired, was open too long, lost its cold chain or is of a withdrawn batch is not to be used. Anything not recorded, or a withdrawn list nobody checked, is Unknown, never usable. A word for no batch, such as "unknown", is not recorded. A batch is the same batch however it is spaced or hyphenated. |
| VX-6 | In a recall, a dose with no batch or no product recorded, or with the batch and another product, cannot be ruled out, and is listed. A matching dose with no person is counted. A word for nothing, such as "unknown" or "N/A", is not recorded. A batch that differs only in spacing or punctuation cannot be ruled out. |
| VX-7 | The rules hold no clinical figure. `content` holds what was copied from published documents: each figure names its document, the edition and the day it was read, says what it leaves out, and says that no clinician has reviewed it until one has. |
| VX-8 | When a dose counts and when it is offered are two ages and two intervals, as in the source. A dose with no overdue age is due, never overdue. A dose that may be left out past its age is left out only then, or when the interval from the last dose puts its first offer past that age, and never as the last of a course. |
| VX-9 | A cold chain is kept only when the coldest and the warmest are recorded and both are in the range. |

## Open questions

| Id | Question | Who |
|---|---|---|
| VX-OQ-1 | The UK's schedule is the first, chosen because its licence allows it. Who reviews it, and who watches for its changes? Which country is next? | clinician, maintainer |
| VX-OQ-2 | From which dose does an interval run when the one before did not count, and does a reported dose count? | clinician |
| VX-OQ-3 | Which codes name a vaccine and the courses it belongs to, so that a difference in spelling does not hide a dose? | clinical safety officer |
| VX-OQ-4 | Who decides about a vial whose cold chain was broken, and how is that recorded? | pharmacist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): eight hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
