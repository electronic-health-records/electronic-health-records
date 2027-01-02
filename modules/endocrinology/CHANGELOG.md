# Changelog — Endocrinology

## 2027-01-02 — A course that ends before it began is not "no"

- **Fixed (clinical, H-003):** Ending before the look-back, it counted as no time on the medicine.
- **Not done or not verified:** Nothing searches for such records. No clinician has reviewed the change.

## 2026-12-26 — A later clock cannot clear a low (AD-64)

- **Fixed (clinical, H-001)** A glucose reading dated after now blocks No. A known open low keeps its deadline. Otherwise the answer is Unknown.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 2026-12-25 — The module starts

- **Added:** `endocrinology-safety` (`glucose`: a glucose reading and the check after a low one; `steroid`: whether somebody may depend on steroid medicine). Three hazards, none accepted or closed.
- **Not done or not verified:** any limit, dose or time, insulin and its doses, conversion between units, treatment of a low glucose, a diagnosis of diabetes, the thyroid, sick-day rules; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
