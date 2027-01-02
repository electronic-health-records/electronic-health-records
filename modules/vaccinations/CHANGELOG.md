# Changelog — Vaccinations

## 2027-01-02 — A batch number with a space or a hyphen is still the batch

- **Fixed (clinical, H-005, H-006):** A recall of `AB1234` left out a dose recorded as `AB 1234` or `AB-1234`, and such a vial could be usable.
- **Not done or not verified:** Two different batches that differ only in punctuation would both be caught, on the cautious side. The record does not call these two rules. No clinician has reviewed the change.

## 2027-01-02 — A word for nothing is nothing

- **Fixed:** `unknown` or `N/A` passed where a source or a person is required; only a blank was refused.\n- **Not done or not verified:** only words on the shared list are refused. Reasons (why something was not done) still accept any words. No clinician has reviewed it.

## 2027-01-02 — A dose that cannot be offered in its age does not end the course

- **Fixed (clinical):** when the spacing from the last dose put a skippable dose past its latest age, the whole course read as past the latest age while a later dose was owed. Only schedules a caller supplies are affected, not the built-in UK one.
- **Not done or not verified:** no clinician has reviewed the change.

## 2026-12-25 - The word "unknown" is not an answer

- **Fixed (clinical):** a person whose batch was written "unknown" or "N/A" was left out of a recall, as if the batch were another. They are listed as somebody who cannot be ruled out. A vial with such a batch was usable and is Unknown; a dose whose disease is such a word was passed over and makes the course Unknown (H-005, H-006).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.

## 2026-12-24 - The record uses this module

- **Changed:** the record's service takes the crate as a library (RC-5): it stores vaccinations and asks these rules where a person stands. `content::ALL` and `content::find` name the sets that are held. No rule and no figure changed.
- **Not done / not verified:** no clinician has reviewed it. The rules for a vial, a withdrawn batch and the storage range are not used by the record.

## 2026-12-24 — The first clinical content

- **Added:** `content`, the first clinical content: the UK's routine childhood schedule (14 diseases, for children born from 2025, and two single doses in adolescence), ten questions before a dose and the storage range, copied from the UK Health Security Agency's schedule and Green Book, with each document's edition and the day it was read. `cold_chain` in `vial`.
- **Changed:** a dose of a schedule has an age and an interval at which it counts, and another at which it is offered, because the source has; the age at which it is overdue may be absent; and a dose may be left out past its age. One more hazard (H-008).
- **Not done or not verified:** no clinician has checked the figures. The chapters on tetanus, pertussis, polio, hepatitis B, mumps and rubella were not read. Nothing looks for a newer edition. Everybody the schedule does not cover is listed in it. Not for clinical use.

## 2026-12-24 — The module starts

- **Added:** the safety crate: `schedule` (which doses count, and the next one), `screen` (the questions before a dose), `vial` (may this vial be used) and `trace` (who had a withdrawn batch). Seven hazards, none accepted or closed.
- **Not done or not verified:** any vaccine, schedule, interval, question or limit (the caller supplies each with its source), the spacing between different courses (two live vaccines, say), a vaccination record or its storage, appointments and invitations, stock, consent, adverse events, codes for vaccines, reporting to a registry, a service, a UI. The record itself still stores no immunisations (RC-5 in the root backlog). No clinician has reviewed anything. Not for clinical use.
