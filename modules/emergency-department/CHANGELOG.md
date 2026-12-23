# Changelog — Emergency department

## 2026-12-23 — A treatment in the future does not meet a target (AD-27)

- **Fixed (clinical, H-002):** a treatment time after now counted as the target met, or met late. It is Unknown.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet.

## 2026-12-21 — The module starts

- **Added:** the flow crate (`clock`, `board`). four hazards, none accepted or closed.
- **Not done or not verified:** triage itself (no Manchester or ESI table is built in or was read), a tracking board screen, storage, a service, a UI, a patient identity link. No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
