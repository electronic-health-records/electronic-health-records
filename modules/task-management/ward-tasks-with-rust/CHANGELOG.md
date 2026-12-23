# Changelog — ward-tasks

## Unreleased — 2026-12-23: An acknowledgement in the future does not count (AD-27)

- **Fixed (clinical, H-001):** a handover item acknowledged at a time after now counted as handed over. It does not, and a handover that is itself after now is not complete.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet. An acknowledgement dated before the handover still counts.

## 0.1.0 — 2026-12-21

- **Added:** the tasks crate (`workflow`: validation and checked moves; `due`: the deadline state and an overdue count that says how many more could be; `handover`: acknowledgement and urgent items past a deadline).
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in; the crate has run only on one machine and not in hosted CI. Not for clinical use.
