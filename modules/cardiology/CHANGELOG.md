# Changelog — Cardiology

## 2027-01-02 — A time below zero is no rule

- **Fixed:** a rule with a negative time after the start of pain was used.\n- **Not done or not verified:** no upper bound is set.

## 2026-12-26 — Count exact decimal changes in both directions (AD-69)

- **Fixed (H-001)** An exact decimal change now counts up or down. The same comparison covers both ends of a result below the measuring limit. A scale too wide for checked subtraction gives Unknown.
- **Not verified** Tests use invented values. No clinical review or integration with the record. The shortest decimal form of a supplied number cannot recover precision lost before the call.

## 2026-12-25 — The module starts

- **Added:** `cardiology-safety` (`serial`: two blood samples compared for a change; `stent`: whether the time that a medicine must go on for a stent has passed). Three hazards, none accepted or closed.
- **Not done or not verified:** any test, limit, change or time that matters, reading of an electrocardiogram, a diagnosis, rhythm, blood pressure, heart failure, pacemakers, which medicines a stent needs; storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
