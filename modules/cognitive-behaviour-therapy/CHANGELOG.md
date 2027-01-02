# Changelog — Cognitive behaviour therapy

## 2027-01-02 — Two outcomes at one time no longer depend on their order

- **Fixed (clinical, H-003):** Whether to contact somebody turned on which record came first. One written twice alike now counts once.
- **Not done or not verified:** A "yes" to the risk question stamped after now is still ignored, as a test requires; a clinician should decide that. No clinician has reviewed the change.

## 2026-12-26 — The module starts

- **Added:** `cognitive-behaviour-therapy-safety` (`risk`: whether somebody was asked whether they think of harming themselves, and what came of a yes; `absence`: whether somebody has missed so many sessions in a row that they should be contacted). Three hazards, none accepted or closed.
- **Not done or not verified:** any questionnaire or score (the psychology module holds totals and changes), a prediction of who will harm themselves, how many sessions missed are enough, a plan for safety, what is said in therapy, homework, who should have this therapy; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
