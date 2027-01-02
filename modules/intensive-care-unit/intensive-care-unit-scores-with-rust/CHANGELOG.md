# Changelog

## Unreleased

- An impossible blood pressure, urine output or catecholamine rate no longer drops the floor to 0 when another input proves more (ICU-S3, ICU H-001). The organ still has no score and there is still no total. Reachable through the API only; the form refuses such values. Not reviewed by a clinician.

- SOFA input decoding rejects unknown fields, including those in `vasopressors` (AD-25). The calculation for omitted urine output is unchanged and awaits clinical review.

## 0.1.0 - 2026-12-21 (not published)

- **Added:** the original SOFA score, the CAM-ICU screen with RASS, the ICU Liberation bundle record, and the flowsheet rule that only a validated reading is charted. 38 tests, each band at both edges.
- **Not done / not verified:** the thresholds come from search summaries of the published tables, not the papers; no clinician reviewed them; SOFA-2, APACHE, paediatric scores, plausible-range checks and storage are not built. Not for clinical use.
