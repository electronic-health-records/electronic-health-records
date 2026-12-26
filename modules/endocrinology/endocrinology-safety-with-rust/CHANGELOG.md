# Changelog — endocrinology-safety

## Unreleased — 2026-12-26 — A later clock cannot clear a low (AD-64)

- **Fixed (clinical, H-001)** A glucose reading dated after now blocks No. A known open low keeps its deadline. Otherwise the answer is Unknown.
- **Not verified** Synthetic tests only. No clinical review or integration with the record.

## 0.1.0 — 2026-12-25

- **Added:** `glucose`: a glucose reading and the check after a low one; `steroid`: whether somebody may depend on steroid medicine.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.
