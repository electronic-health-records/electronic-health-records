# Changelog — Pharmacy and medication safety

## 2027-01-02 — A medicine listed as unknown is undecided

- **Fixed (clinical, H-004):** `unknown` with the decision Continue was reconciled and could complete the list.
- **Not done or not verified:** Reasons for a change or a stop still take any words. No clinician has reviewed the change.

## 2027-01-02 — A word for nothing is nothing

- **Fixed:** `unknown` or `N/A` passed where a source or a person is required; only a blank was refused.\n- **Not done or not verified:** only words on the shared list are refused. Reasons (why something was not done) still accept any words. No clinician has reviewed it.

## 2027-01-02 — A renal rule with no source gives no limit

- **Fixed:** a dose limit was given from a rule that names no source.\n- **Not done or not verified:** the interaction and allergy rules were not checked for the same.

## 2026-12-31 - A medicine with no name is unchecked

- **Fixed (clinical, H-002):** the interaction check dropped a blank medicine, so a list with one read as fully checked. It is now in `unchecked`, once, as an empty string, and a blank name in the knowledge base matches no medicine.
- **Not done or not verified:** a caller must show the empty string as "a medicine with no name"; nothing calls the crate yet. The words for nothing, such as "unknown" (RX-1), are reported as they are written. No clinician has reviewed this.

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
