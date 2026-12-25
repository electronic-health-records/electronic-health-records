# Obstetrics — Living Specification

> Source of truth for this module. The crate's own [spec](../obstetrics-safety-with-rust/spec/index.md) rules its internals.

**NOT FOR CLINICAL USE.** Milestone M0. No clinician has reviewed any rule here.

## Purpose

Blood loss after a birth is written down in pieces, some of them never measured, and nobody adds them up until it is late. A pregnancy often has two due dates, from the last period and from a scan, and each person counts from another. This module holds both rules: a running total that says what was never measured, and a length of pregnancy that is counted only from the one date that a named person agreed.

## Scope

**Built:** `loss`: the blood lost, added up, with what was only estimated, what was never measured, and the level that it has reached; `due`: how far a pregnancy is, from the one agreed due date.

**Not built:** any level of blood loss or what to do at it, the length of a pregnancy, how a due date is worked out or which one to agree, charts of labour, the baby's heartbeat, growth or movements, blood group and antibodies, medicines in pregnancy, early-warning charts for mother and baby (the maternity and neonatal module holds them), the newborn (the neonatology module), whether somebody may be pregnant (the gynaecology module); storage, a service, a UI.

**Standalone.** The record does not call this module and it does not call the record.

**No clinical content is built in.** Everything clinical is data the caller supplies with its source. The crate's tests use invented numbers.

## Sources, and what was not read

**None.** No guideline, protocol or paper was read for these rules, and none is quoted. The hazards are an engineer's, from what commonly goes wrong; a clinician has to say what is missing.

## Requirements

| Id | Requirement |
|---|---|
| OBS-1 | Every loss that has a usable amount is added up. One that has none is listed, and is never counted as nothing. |
| OBS-2 | The level is the highest one that the total has reached. With a loss that was not measured, the true level may be higher; below every level it is then Unknown. |
| OBS-3 | What was only estimated is told apart from what was measured. No loss on record is Unknown, never no loss. |
| OBS-4 | A length of pregnancy is counted only from a due date that a named person agreed. None, or two that differ, is Unknown, and so is a length that cannot be. |
| OBS-5 | No clinical content is built in. |

## Open questions

| Id | Question | Who |
|---|---|---|
| OBS-OQ-1 | Which levels of blood loss does a site use, after which kind of birth, and what is done at each? | obstetrician, midwife |
| OBS-OQ-2 | Who agrees a due date, from what, and may it be changed later? | obstetrician, midwife, clinical safety officer |

## Hazards

[`governance/clinical-safety/hazard-log.csv`](../governance/clinical-safety/hazard-log.csv): three hazards, none accepted or closed. Only a Clinical Safety Officer may do that.
