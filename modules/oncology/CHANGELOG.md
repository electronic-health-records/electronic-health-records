# Changelog — Oncology

## 2027-01-02 — A word for nothing is nothing

- **Fixed:** `unknown` or `N/A` passed where a source or a person is required; only a blank was refused.\n- **Not done or not verified:** only words on the shared list are refused. Reasons (why something was not done) still accept any words. No clinician has reviewed it.

## 2027-01-02 — A name that differs only in capitals is the same check or agent

- **Fixed (clinical):** a newer out-of-limit result named with other capitals was ignored and an older passing one used, so the cycle came out clear (H-001). A lifetime dose recorded with other capitals gave Unknown, not Over.
- **Not done or not verified:** other ways of writing one name (a synonym, a code) are still different names. No clinician has reviewed the change.

## 2026-12-24 — The module starts

- **Added:** `oncology-safety` (`cycle`: what stops a cycle and what is not known, against a protocol the caller supplies; `cumulative`: a lifetime dose as Within, Over or Unknown). Three hazards, none accepted or closed.
- **Not done or not verified:** protocols, regimens, doses or limits of any kind, dose calculation, staging, multidisciplinary meetings, prescribing; storage, a service and a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
