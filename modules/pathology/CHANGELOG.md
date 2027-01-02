# Changelog — Pathology

## 2027-01-02 — A condition two deep can be complete

- **Fixed (clinical, H-001):** A report could never be complete, or asked for an item that did not apply.
- **Not done or not verified:** No pathologist has reviewed the reading of a chain. No clinician has reviewed the change.

## 2027-01-02 — A word for nothing is nothing

- **Fixed:** `unknown` or `N/A` passed where a source or a person is required; only a blank was refused.\n- **Not done or not verified:** only words on the shared list are refused. Reasons (why something was not done) still accept any words. No clinician has reviewed it.

## 2027-01-02 — A condition holds whatever the capitals

- **Fixed:** an answer `Yes` did not meet a condition on `yes`, so the item that depends on it was never asked for.\n- **Not done or not verified:** other spellings of an answer (`y`) do not match.

## 2026-12-24 — The module starts

- **Added:** `pathology-reports` (`dataset`: what a report still lacks, with items that apply only if another says so; `versions`: the version that counts, and who has read only an older one). Three hazards, none accepted or closed.
- **Not done or not verified:** datasets of any kind, coded diagnoses, staging, a report editor, sending a report or a message, second opinions; storage, a service and a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
