# Changelog — Task management and handover

## 2027-01-02 — A handover to nobody named is not complete

- **Fixed (clinical, H-001):** `to: "N/A"`, acknowledged by `N/A`, read as a complete handover.
- **Not done or not verified:** A person whose name is one of these words, such as `Na`, cannot be named. No screen calls this crate. No clinician has reviewed the change.

## 2027-01-02 — A handover to oneself in other capitals

- **Fixed:** `alice` handing over to `Alice` read as complete.
- **Not done or not verified:** the acknowledging name must still be written as the incoming one is.

## 2026-12-26 — Count acknowledgements from handover through now (AD-50)

- **Fixed (clinical, H-001)** An earlier acknowledgement leaves the item outstanding and, if urgent and past its deadline, overdue. Both time endpoints count.
- **Not verified** No clinician has reviewed this change. The record does not call this crate.

## 2026-12-23 — An acknowledgement in the future does not count (AD-27)

- **Fixed (clinical, H-001):** a handover item acknowledged at a time after now counted as handed over. It does not, and a handover that is itself after now is not complete.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet. An acknowledgement dated before the handover still counts.

## 2026-12-21 — The module starts

- **Added:** the tasks crate (`workflow`: validation and checked moves; `due`: the deadline state and an overdue count that says how many more could be; `handover`: acknowledgement and urgent items past a deadline). six hazards, none accepted or closed.
- **Not done or not verified:** storage, a task list or handover screen, a service, a UI, assignment and rota rules, notifications, links to the patient record, any clinical task type or handover content. No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
