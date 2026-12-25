# Changelog — Pharmacy and medication safety

## 2026-12-25 - The word "unknown" is not an answer

- **Fixed (clinical):** an allergy list that says "unknown" or "N/A" was Clear for every medicine, and so was a medicine named that way. Both are Unknown (H-001).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.

## 2026-12-23 — Part-blank allergy lists and clashing decisions (AD-27)

- **Fixed (clinical, H-001):** an allergy list with a name and a blank was Clear when the name did not match. It is Unknown; a match is still a Conflict. A medicine with no name was Clear and is Unknown.
- **Fixed (clinical, H-004):** "Aspirin" stopped and "aspirin" continued counted as decided. Decisions that differ leave the medicine undecided; the same decision twice is one. A medicine with no name on the list from before was dropped and is now undecided.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet.

## 2026-12-21 — The module starts

- **Added:** the safety crate (`allergy`, `interaction`, `renal`, `reconcile`). five hazards, none accepted or closed.
- **Not done or not verified:** any drug knowledge (every interaction, cross-reaction and renal rule is supplied by the caller with its source), a formulary, prescribing, dispensing, administration, a service, a UI, a drug database licence. No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
