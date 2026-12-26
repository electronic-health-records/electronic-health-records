# Gastroenterology — Living Specification

> Source of truth for this module. The crate's own [spec](../gastroenterology-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

An examination that stopped half way and found nothing is easily read as a clear one, and a feeding tube that has moved looks the same from outside. This module holds both rules: nothing found counts only when the whole was seen clearly, and a tube is used only after a check made since it last moved.

## Scope

**Built:** `examination`: whether nothing found came from a whole examination; `tube`: whether a feeding tube may be used.

**Not built:** any way of checking a tube or how long a check lasts, scores for how clean the bowel was, when to examine again, bleeding, liver disease, feeding plans; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| GAS-1 | Nothing found is told as such only when the whole was reached and the view was clear. Otherwise what was missing is told with it. |
| GAS-2 | What was found is told, and whether the examination was whole. Findings that nobody recorded are Unknown. |
| GAS-3 | A tube may be used only when its latest check, by a named person and by a way that the caller accepts, found it in place, after it was put in and after it last moved, and not too long ago. |
| GAS-4 | A latest check through now that found the tube elsewhere stops use, whoever made it and however. A move at an unknown time or any check after now requires a new check and cannot clear that refusal. |
| GAS-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| GAS-OQ-1 | Which ways of checking a tube are accepted, and how long does a check last? | gastroenterologist, nurse, clinical safety officer |
| GAS-OQ-2 | What counts as a clear view, and who says so? | gastroenterologist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
