# Changelog — Immunotherapy

## 2027-01-02 — A reaction from a clock that runs ahead still counts

- **Fixed (clinical, H-003):** A reaction stamped after `now` was dropped, and an earlier all-clear gave "may leave".
- **Not done or not verified:** A reaction stamped before the last injection is still taken to be about something else; two injections minutes apart need a decision. No clinician has reviewed the change.

## 2027-01-02 — A symptom near the first dose may be due

- **Fixed:** with no time for the last dose, a symptom soon after the first read as unknown.\n- **Not done or not verified:** no clinician has reviewed it.

## 2026-12-26 — The module starts

- **Added:** `immunotherapy-safety` (`late`: whether a new symptom can come from immunotherapy that somebody had, perhaps months ago; `stay`: whether somebody may leave after an injection that can set off a severe reaction). Three hazards, none accepted or closed.
- **Not done or not verified:** any time after a dose, any length of the wait, which symptoms, how bad a side effect is and how to treat it, blood tests before a dose, who should have immunotherapy, treatments made from the person's own cells, treatment that weakens somebody's defences and allergy labels (the immunology module holds them); storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
