# Cognitive behaviour therapy — Living Specification

> Source of truth for this module. The crate's own [spec](../cognitive-behaviour-therapy-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A course of talking therapy goes on for weeks, and the danger is in what one week did not say: the session where nobody asked about self-harm, and the person who stopped coming and whom nobody called. This module holds both rules: a session where nobody asked is Unknown and never "no", and sessions missed in a row are told until somebody has spoken to the person.

## Scope

**Built:** `risk`: whether somebody was asked whether they think of harming themselves, and what came of a yes; `absence`: whether somebody has missed so many sessions in a row that they should be contacted.

**Not built:** any questionnaire or score (the psychology module holds totals and changes), a prediction of who will harm themselves, how many sessions missed are enough, a plan for safety, what is said in therapy, homework, who should have this therapy; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| CBT-1 | A yes that nobody took on is ActNow. A yes stands, whoever took it on, until the person is asked again and says no. |
| CBT-2 | They said no only when they said so in the last session. A later session where nobody asked, or where they gave no answer, makes it Unknown. |
| CBT-3 | Contact is told when the sessions that are known to be missed, in a row up to now, reach the caller's number. One whose outcome nobody wrote may be missed, so it can make the answer Unknown. Two different outcomes written for one time are not known. |
| CBT-4 | A session that the service cancelled counts neither way. Speaking to the person starts the count again; leaving a message does not. |
| CBT-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| CBT-OQ-1 | Who has to take on a yes, how soon, and what if they cannot be reached? | clinical psychologist or psychiatrist |
| CBT-OQ-2 | How many sessions missed in a row are enough, and is it fewer for somebody who said yes before? | clinical psychologist or psychiatrist |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
