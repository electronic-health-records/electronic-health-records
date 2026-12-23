# Changelog — Pharmacy and medication safety

## 2026-12-23 — Part-blank allergy lists and clashing decisions (AD-27)

- **Fixed (clinical, H-001):** an allergy list with a name and a blank was Clear when the name did not match. It is Unknown; a match is still a Conflict. A medicine with no name was Clear and is Unknown.
- **Fixed (clinical, H-004):** "Aspirin" stopped and "aspirin" continued counted as decided. Decisions that differ leave the medicine undecided; the same decision twice is one. A medicine with no name on the list from before was dropped and is now undecided.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet.

## 2026-12-21 — The module starts

- **Added:** the safety crate (`allergy`, `interaction`, `renal`, `reconcile`). five hazards, none accepted or closed.
- **Not done or not verified:** any drug knowledge (every interaction, cross-reaction and renal rule is supplied by the caller with its source), a formulary, prescribing, dispensing, administration, a service, a UI, a drug database licence. No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
