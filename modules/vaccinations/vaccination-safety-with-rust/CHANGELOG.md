# Changelog — vaccination-safety

## 0.1.1 — 2026-12-25

- **Fixed (clinical, 2026-12-25):** a person whose batch was written "unknown" or "N/A" was left out of a recall, as if the batch were another. They are listed as somebody who cannot be ruled out. A vial with such a batch was usable and is Unknown; a dose whose disease is such a word was passed over and makes the course Unknown (H-005, H-006).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.

## 0.1.0 — 2026-12-24

- **Note:** this is the first version made for crates.io. The electronic health record's service uses the crate as a library to show what the UK childhood schedule says of a person's record. No clinician has reviewed it. Not for clinical use.
- **Added:** `content`, the first clinical content: the UK's routine childhood schedule (14 diseases, for children born from 2025, and two single doses in adolescence), ten questions before a dose and the storage range, copied from the UK Health Security Agency's schedule and Green Book, with each document's edition and the day it was read. `cold_chain` in `vial`.
- **Changed:** a dose of a schedule has an age and an interval at which it counts, and another at which it is offered, because the source has; the age at which it is overdue may be absent; and a dose may be left out past its age.
- **Not done or not verified:** no clinician has checked the figures. The chapters on tetanus, pertussis, polio, hepatitis B, mumps and rubella were not read. Nothing looks for a newer edition. Everybody the schedule does not cover is listed in it. Not for clinical use.
- **Added:** the safety crate: `schedule` (which doses count, and the next one), `screen` (the questions before a dose), `vial` (may this vial be used) and `trace` (who had a withdrawn batch).
- **Not done or not verified:** no clinician has reviewed anything; no clinical content was built in at that point. Not for clinical use.
