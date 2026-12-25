# Changelog — pharmacy-safety

## Unreleased — 2026-12-23: Part-blank allergy lists and clashing decisions (AD-27)

- **Fixed (clinical, 2026-12-25):** an allergy list that says "unknown" or "N/A" was Clear for every medicine, and so was a medicine named that way. Both are Unknown (H-001).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.
- **Fixed (clinical, H-001):** an allergy list with a name and a blank was Clear when the name did not match. It is Unknown; a match is still a Conflict. A medicine with no name was Clear and is Unknown.
- **Fixed (clinical, H-004):** "Aspirin" stopped and "aspirin" continued counted as decided. Decisions that differ leave the medicine undecided; the same decision twice is one. A medicine with no name on the list from before was dropped and is now undecided.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet.

## 0.1.0 — 2026-12-21

- **Added:** the safety crate (`allergy`, `interaction`, `renal`, `reconcile`).
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in; the crate has run only on one machine and not in hosted CI. Not for clinical use.
