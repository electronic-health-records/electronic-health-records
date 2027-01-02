# Changelog — Psychology

## 2027-01-02 — Two unnamed versions are not the same version

- **Fixed (clinical, H-003):** Two scores with a version of `""` or `unknown` were compared and could read as better.
- **Not done or not verified:** Scores recorded without a version can no longer be compared at all. No clinician has reviewed the change.

## 2027-01-02 — A word for nothing is nothing

- **Fixed:** `unknown` or `N/A` passed where a source or a person is required; only a blank was refused.\n- **Not done or not verified:** only words on the shared list are refused. Reasons (why something was not done) still accept any words. No clinician has reviewed it.

## 2026-12-24 — The module starts

- **Added:** `psychology-measures` (`score`: a total or its range, and the answers that need somebody now; `change`: a change between two scores of one questionnaire). Three hazards, none accepted or closed.
- **Not done or not verified:** any questionnaire, cut-offs or severity bands, risk assessment, therapy notes and who may read them, appointments, crisis plans; storage, a service and a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
