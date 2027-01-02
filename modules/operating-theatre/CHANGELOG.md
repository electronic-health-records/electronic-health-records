# Changelog — Operating theatre

## 2027-01-02 — A reason that says nothing is no reason

- **Fixed:** an item not applicable for the reason "-" or "unknown" let a phase proceed.\n- **Not done or not verified:** any other words are still accepted as a reason.

## 2026-12-21 — The module starts

- **Added:** the safety crate (`checklist`, `count`). four hazards, none accepted or closed.
- **Not done or not verified:** any checklist content (the WHO Surgical Safety Checklist items were not read and are not built in), scheduling (see patient administration, OT-OQ-1), a theatre list, consent, implants, storage, a service, a UI. No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
