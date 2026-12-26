# Changelog — gastroenterology-safety

## Unreleased — 2026-12-26 — Recognise a check dated after now (AD-64)

- **Fixed (clinical, H-001)** A future check requires CheckFirst with a reason, even after a valid check. A current finding of Elsewhere still gives No.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 0.1.0 — 2026-12-25

- **Added:** `examination`: whether nothing found came from a whole examination; `tube`: whether a feeding tube may be used.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.
