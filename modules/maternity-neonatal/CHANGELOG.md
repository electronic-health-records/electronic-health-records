# Changelog — Maternity and neonatal

## 2027-01-02 — The result says which chart made it

- **Fixed (clinical, H-005):** The hazard log said the chart was named in the result, and it was not.
- **Not done or not verified:** Nothing checks that the chart suits the patient. A stored result from before has no chart fields and will not read back. No clinician has reviewed the change.

## 2027-01-02 — A word for nothing is nothing

- **Fixed:** `unknown` or `N/A` passed where a source or a person is required; only a blank was refused.\n- **Not done or not verified:** only words on the shared list are refused. Reasons (why something was not done) still accept any words. No clinician has reviewed it.

## 2027-01-02 — A chart with no source scores nothing

- **Fixed (clinical):** such a chart could answer that no response was triggered.
- **Not done or not verified:** no clinician has reviewed the change.

## 2026-12-26 — Account for unmatched observations (AD-50)

- **Fixed (clinical, H-006)** An unmatched name now appears after the chart parameters with a reason. It withholds the total and any No, preserving triggers from known readings. Blank or duplicate chart names invalidate the chart.
- **Not verified** No clinician has reviewed this change. The record does not call this crate.

## 2026-12-23 — Two readings with one name are not scored (AD-27)

- **Fixed (clinical, H-006, new):** of two readings with the same name the first was scored, so their order decided whether the chart triggered. Neither is scored now, there is no total, and the note says why.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet. Names are compared exactly, so a reading under another spelling is still ignored.

## 2026-12-21 — The module starts

- **Added:** the observations crate (`chart`: a chart as data, `validate`, `score`). five hazards, none accepted or closed.
- **Not done or not verified:** any actual chart (no modified obstetric early-warning score, no neonatal score and no partogram is built in or was read), a partogram, a growth chart, storage, a service, a UI. No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
