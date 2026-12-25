# Changelog — Paediatrics

## 2026-12-25 — A new weight is compared with the last one

- **Added:** `weight` in the safety crate: whether a new weight is in line with the last one, so that a slip of the decimal point is seen before a dose is worked out from it (PED-6, H-006, open question PED-OQ-4).
- **Not done or not verified:** how far a weight may be from the last one is the caller's to supply. `dose` does not call it, so a caller has to. A first weight has nothing to be compared with. No clinician has reviewed this and no source was read. Not for clinical use.

## 2026-12-21 — The module starts

- **Added:** the safety crate (`dose`, `select`). five hazards, none accepted or closed.
- **Not done or not verified:** any rate, ceiling or age range (the caller supplies each with its source), a paediatric early-warning chart, growth charts, storage, a service, a UI, a link to the intensive care module (ICU-5, H-009). No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
