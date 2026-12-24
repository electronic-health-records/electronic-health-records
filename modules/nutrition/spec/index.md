# Nutrition — Living Specification

> Source of truth for this module. The crate's own [spec](../nutrition-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Poor nutrition is easy to miss, because what is missing looks like nothing wrong: a question left blank in a screening, a meal nobody wrote down, an allergy nobody asked about, a tube nobody checked. This module starts with the rules that need no database, and each says so when it does not know.

## Scope

**Built:** the safety crate: `screening` (a score by a tool, and when the next is due), `weight` (change between two weights), `diet` (may this food be served), `intake` (what was eaten against a target) and `tube` (was a feeding tube checked).

**Not built:** any screening tool, band, target, texture scale or accepted method (the caller supplies each with its source), body mass index, energy or fluid needs, refeeding risk, feed rates and prescriptions, parenteral nutrition, fluid balance, menus, a dietitian's assessment or care plan, a service, a UI. The record itself has no nutrition assessment (EM-3 in the root backlog).

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or rule is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No screening tool, threshold, texture scale or method of checking a tube is built in or was read. Named tools and scales may need a licence (NU-OQ-1; OQ-M2 at the root). The tests use invented questions, numbers and foods.

## Requirements

| Id | Requirement |
|---|---|
| NU-1 | A screening with a question unanswered, or answered in a way the tool does not know, has no score: only the lowest band it can end in is told, with what is missing. A tool that names no source or makes no sense is Unknown. |
| NU-2 | A person with no finished screening is due for one, never at low risk. |
| NU-3 | A missing weight is Unknown, never "no change". A weight outside the caller's range, or a change larger than they allow for, is to be checked. A change built on a weight that was not measured says so. |
| NU-4 | Food is never "may serve" without a diet order, an answer about allergies, a texture, and, when anything is to be left out, its ingredients. Anything that rules it out shows whatever else is missing. |
| NU-5 | A meal nobody recorded is unrecorded, never nothing eaten. A target is missed only when every meal is recorded. |
| NU-6 | A feeding tube is confirmed only by a named person's check, by an accepted method, after it was placed and after it may last have moved, for as long as the rule says. Everything else is not confirmed. |
| NU-7 | No clinical knowledge is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| NU-OQ-1 | Which screening tool and which texture scale does a site use, under what licence, and who reviews them? | maintainer, dietitian |
| NU-OQ-2 | Which checks of a tube's position count, how long does one hold, and what may have moved a tube? | clinical safety officer |
| NU-OQ-3 | Which names or codes are used for allergens and ingredients, so that a difference in spelling does not hide one? | clinical safety officer, dietitian |
| NU-OQ-4 | May a feed that is already running go on when a check ends? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): six hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
