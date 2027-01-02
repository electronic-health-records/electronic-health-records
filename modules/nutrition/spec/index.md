# Nutrition — Living Specification

> Source of truth for this module. The crate's own [spec](../nutrition-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Poor nutrition is easy to miss, because what is missing looks like nothing wrong: a question left blank in a screening, a meal nobody wrote down, an allergy nobody asked about, a tube nobody checked. This module starts with the rules that need no database, and each says so when it does not know.

## Scope

**Built:** the safety crate: `screening` (a score by a tool, and when the next is due), `weight` (change between two weights), `diet` (may this food be served), `intake` (what was eaten against a target) `tube` (was a feeding tube checked), `criteria` (criteria for malnutrition held against what was recorded) and `content` (the GLIM criteria of 2019; unreviewed).

**Not built:** any screening tool, band, target, texture scale or accepted method (the caller supplies each with its source), criteria for children, energy or fluid needs, refeeding risk, feed rates and prescriptions, parenteral nutrition, fluid balance, menus, a dietitian's assessment or care plan, a service or a UI of its own.

**Used by the record, in part.** The record's service uses `criteria`, `weight` and `content` as a library, by path (EM-3, H-110 of the record's log): it stores the assessments, and asks these rules what the criteria say. It does not use `screening`, `diet`, `intake` or `tube`. This module knows nothing of the record, holds no patient data, and can be used without it.

**The rules hold no clinical figure.** Each range, threshold or table is data: the caller supplies it with its source, or `content` holds it. The tests of the rules, but for those of the criteria, use invented numbers.

## Sources, and what was not read

**Read on 2026-12-24, and used:** [GLIM criteria for the diagnosis of malnutrition](https://pmc.ncbi.nlm.nih.gov/articles/PMC6438340/) (Cederholm, Jensen, Correia and others, J Cachexia Sarcopenia Muscle 2019;10:207-217), under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/): tables 3 and 4 and their notes, and the definitions of reduced muscle mass, reduced intake and inflammation in table 3, word for word. Four readings are ours: adults from 18 years; six months as 183 days; the older figures from 70, where table 3 says over 70 and table 4 says 70 or over; and that a low index by the figures for Asia has no severe grade, because the report gives none. A review in 2025 is said, in a search summary only, to change none of these; it was not read.

**Looked at, and not built in:**

- **MUST.** Its owner, BAPEN, asks for an application and may ask for a fee (a search summary of its pages). A record may still say which tool a site used and what it said.
- **MST** and the other screening tools. No licence that allows them here was found.
- **The IDDSI texture scale.** Its page gives CC BY-SA 4.0 and says that derivative works other than translations are not permitted.
- **How a feeding tube is checked.** The NHS alert of 2016 was read in part, and holds neither a pH figure nor how long a check holds.

## Requirements

| Id | Requirement |
|---|---|
| NU-1 | A screening with a question unanswered, or answered in a way the tool does not know, has no score: only the lowest band it can end in is told, with what is missing. A tool that names no source or makes no sense is Unknown. A missing question counts as its lowest choice towards that band. |
| NU-2 | A person with no finished screening is due for one, never at low risk. |
| NU-3 | A missing weight is Unknown, never "no change". A weight outside the caller's range, or a change larger than they allow for, is to be checked. A change built on a weight that was not measured says so. |
| NU-4 | Food is never "may serve" without a diet order, an answer about allergies, a texture, and, when anything is to be left out, its ingredients. Anything that rules it out shows whatever else is missing. A word for nothing, such as "unknown" or "N/A", is not a name. |
| NU-5 | A meal nobody recorded is unrecorded, never nothing eaten. A target is missed only when every meal is recorded. |
| NU-6 | A feeding tube is confirmed only by a named person's check (a word for nothing, such as `unknown`, names nobody and is no source for a rule; a body mass index of zero or less is unknown), by an accepted method, after it was placed and after it may last have moved, for as long as the rule says. Everything else is not confirmed. |
| NU-7 | The rules hold no clinical figure. `content` holds what was copied from a published document, which it names with the day it was read, and which no clinician has reviewed. |
| NU-8 | The criteria for malnutrition are met only by one of each kind (seen, and cause). They are "not met" only when every criterion of a kind was looked at; anything else missing is Unknown, and named. A stage that could be worse says "at least". Somebody under 18, or of unknown age, has no answer. It is never called a diagnosis. |

## Open questions

| Id | Question | Who |
|---|---|---|
| NU-OQ-1 | GLIM asks for a screening by a validated tool first. Which screening tool and which texture scale does a site use, under what licence, and who reviews them? | maintainer, dietitian |
| NU-OQ-2 | Which checks of a tube's position count, how long does one hold, and what may have moved a tube? | clinical safety officer |
| NU-OQ-3 | Which names or codes are used for allergens and ingredients, so that a difference in spelling does not hide one? | clinical safety officer, dietitian |
| NU-OQ-4 | May a feed that is already running go on when a check ends? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): seven hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
