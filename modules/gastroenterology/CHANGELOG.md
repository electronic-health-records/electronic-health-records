# Changelog — Gastroenterology

## 2026-12-26 — Recognise a check dated after now (AD-64)

- **Fixed (clinical, H-001)** A future check requires CheckFirst with a reason, even after a valid check. A current finding of Elsewhere still gives No.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 2026-12-25 — The module starts

- **Added:** `gastroenterology-safety` (`examination`: whether nothing found came from a whole examination; `tube`: whether a feeding tube may be used). Three hazards, none accepted or closed.
- **Not done or not verified:** any way of checking a tube or how long a check lasts, scores for how clean the bowel was, when to examine again, bleeding, liver disease, feeding plans; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
