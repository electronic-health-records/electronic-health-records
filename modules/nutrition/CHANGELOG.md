# Changelog — Nutrition

## 2026-12-24 — Criteria for malnutrition

- **Added:** `criteria`, which holds what was recorded about an adult against published criteria for malnutrition, and `content` with the GLIM criteria of 2019, copied from tables 3 and 4 of the report (CC BY 4.0). One more hazard (H-007).
- **Not done or not verified:** no clinician has checked the figures. No screening tool, texture scale or tube check is built in: MUST needs its owner's permission, and the specification says why for each. Not for clinical use.

## 2026-12-24 — The module starts

- **Added:** the safety crate: `screening` (a score by a tool, and when the next is due), `weight` (change between two weights), `diet` (may this food be served), `intake` (what was eaten against a target) and `tube` (was a feeding tube checked). Six hazards, none accepted or closed.
- **Not done or not verified:** any screening tool, band, target, texture scale or accepted method (the caller supplies each with its source), body mass index, energy or fluid needs, refeeding risk, feed rates and prescriptions, parenteral nutrition, fluid balance, menus, a dietitian's assessment or care plan, a service, a UI. The record itself has no nutrition assessment (EM-3 in the root backlog). No clinician has reviewed anything. Not for clinical use.
