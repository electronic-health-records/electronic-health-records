# Changelog — maternity-observations

## Unreleased — 2026-12-23: Two readings with one name are not scored (AD-27)

- **Fixed (clinical, H-006, new):** of two readings with the same name the first was scored, so their order decided whether the chart triggered. Neither is scored now, there is no total, and the note says why.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet. Names are compared exactly, so a reading under another spelling is still ignored.

## 0.1.0 — 2026-12-21

- **Added:** the observations crate (`chart`: a chart as data, `validate`, `score`).
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in; the crate has run only on one machine and not in hosted CI. Not for clinical use.
