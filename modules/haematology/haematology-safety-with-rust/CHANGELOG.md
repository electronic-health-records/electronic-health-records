# Changelog — haematology-safety

## Unreleased

- **Fixed (clinical, 2026-12-25):** two samples of patients called "unknown" confirmed a blood group, and a wristband and a unit that both say "unknown" had nothing against them. A person who took a sample and is "unknown" counted as a second person. None of these is a match (H-001, H-002).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.

## 0.1.0 — 2026-12-24

- **Added:** `group`: whether a blood group is confirmed by samples taken apart; `unit`: everything against giving one unit to one patient now.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.
