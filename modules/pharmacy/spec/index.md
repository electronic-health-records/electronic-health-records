# Pharmacy and medication safety — Living Specification

> Source of truth for this module. The crate's own [spec](../pharmacy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Medicines are the largest source of avoidable harm. This module starts with the rules that need no database: an allergy check, an interaction check, a renal dose limit and a medicines reconciliation. Each says "unknown" or "unchecked" when it does not know, and never "clear".

## Scope

**Built:** the safety crate (`allergy`, `interaction`, `renal`, `reconcile`).

**Not built:** any drug knowledge (every interaction, cross-reaction and renal rule is supplied by the caller with its source), a formulary, prescribing, dispensing, administration, a service, a UI, a drug database licence.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Each range, threshold, table or chart is data the caller supplies with its source (and, where a chart is concerned, the name of whoever reviewed it). The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No interaction, cross-reaction or renal rule is built in or was read. A drug knowledge base needs a licence and a clinical pharmacist to review it (RX-OQ-1). The tests use invented medicines.

## Requirements

| Id | Requirement |
|---|---|
| RX-1 | Allergies not asked about, or listed as present but not named, are Unknown, never Clear. So is a list with a blank beside the names, unless a name matches, and a medicine with no name. A word for nothing, such as "unknown" or "N/A", is a blank. |
| RX-2 | A medicine the knowledge base does not mention is unchecked, never clear of interactions. So is a medicine with no name: it is listed once, as an empty string, and a blank in the knowledge base matches none. |
| RX-3 | A renal limit with no eGFR, an unusable eGFR, no rule or a rule with no source is Unknown, never "no adjustment"; the most restrictive rule wins. A word for nothing (`unknown`, `N/A`) names nobody and is no source. |
| RX-4 | A medicine nobody decided about, changed or stopped with a blank reason, decided twice in different ways (names are compared ignoring case and spaces) or listed with no name, is undecided, never continued; a list from before that is empty is never complete. A word for nothing is no name. |
| RX-5 | No clinical knowledge is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| RX-OQ-1 | Which drug knowledge base, under what licence, and who reviews its content and updates? | maintainer |
| RX-OQ-2 | Which eGFR formula and which weight does a renal rule use, and what does a site do for a patient whose eGFR is unreliable? | clinician |
| RX-OQ-3 | How does a site spell and code a medicine (names, a national code), so that "unchecked" does not hide a spelling difference? | clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): five hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
