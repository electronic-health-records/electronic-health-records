# Changelog

## Unreleased

- `POST /api/sofa` returns 422 for unknown fields, including those in `vasopressors` (AD-25). Clients sending extra keys must remove them. No scoring rule changed or received clinical review.

## 0.1.0 - 2026-12-21 (not published)

- **Added:** the service: SOFA, CAM-ICU, the bundle and validated flowsheet readings over HTTP, stateless, loopback only. 16 tests through the real router.
- **Not done / not verified:** no sign-in, storage, OpenAPI document or container image; no clinician reviewed any answer; the rules are the scores crate's and carry its caveats (thresholds from summaries, not the papers). Not for clinical use.
