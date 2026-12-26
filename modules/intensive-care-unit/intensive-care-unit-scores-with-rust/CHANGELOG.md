# Changelog

## Unreleased

- SOFA input decoding rejects unknown fields, including those in `vasopressors` (AD-25). The calculation for omitted urine output is unchanged and awaits clinical review.

## 0.1.0 - 2026-12-21 (not published)

- **Added:** the original SOFA score, the CAM-ICU screen with RASS, the ICU Liberation bundle record, and the flowsheet rule that only a validated reading is charted. 38 tests, each band at both edges.
- **Not done / not verified:** the thresholds come from search summaries of the published tables, not the papers; no clinician reviewed them; SOFA-2, APACHE, paediatric scores, plausible-range checks and storage are not built. Not for clinical use.
