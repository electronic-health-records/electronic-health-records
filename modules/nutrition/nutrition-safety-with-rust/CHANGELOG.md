# Changelog — nutrition-safety

## 0.1.0 — 2026-12-24

- **Added:** `criteria`, which holds what was recorded about an adult against published criteria for malnutrition, and `content` with the GLIM criteria of 2019, copied from tables 3 and 4 of the report (CC BY 4.0).
- **Not done or not verified:** no clinician has checked the figures. No screening tool, texture scale or tube check is built in: MUST needs its owner's permission, and the specification says why for each. Not for clinical use.
- **Added:** the safety crate: `screening` (a score by a tool, and when the next is due), `weight` (change between two weights), `diet` (may this food be served), `intake` (what was eaten against a target) and `tube` (was a feeding tube checked).
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in; nothing calls the crate. Not for clinical use.
