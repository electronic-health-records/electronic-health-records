# Histology — Living Specification

> Source of truth for this module. The crate's own [spec](../histology-tracking-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

A slide read for the wrong patient is a wrong diagnosis for two people. This module holds the two rules that keep a specimen, its blocks and its slides together: every part must lead back to one specimen of its own case, and a container is accepted only when everything the laboratory compares is there and the same. A broken trail is "not known", never a best guess.

## Scope

**Built:** `trace`: the problems in a set of specimens, blocks and slides, and the specimen a part came from; `receive`: a container against its request.

**Not built:** printing labels, barcodes, stains, fixation times, a laboratory system interface, storage and disposal of tissue, consent to keep tissue; storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| HIS-1 | A block comes from a specimen; a slide comes from a block or a specimen; a specimen comes from nothing. Each names a part that is there, of the same case. A word for nothing, such as "unknown", is no identifier and no case. |
| HIS-2 | The specimen of a part is given only when each step to it can be followed and no identifier on the way is used twice. Otherwise it is Unknown, with the reason. |
| HIS-3 | A container is accepted only when the laboratory compares at least one thing and each is present on both and the same. A blank is not a match, and neither is the same word for nothing on both, such as "unknown" or "N/A". |
| HIS-4 | The number of containers received is compared with the number sent; a number nobody wrote is not a match. |
| HIS-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| HIS-OQ-1 | Which details must a laboratory compare on a container, and how many? | clinical safety officer |
| HIS-OQ-2 | May a block be made from another block (re-embedding), and how is it then numbered? | clinician |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
