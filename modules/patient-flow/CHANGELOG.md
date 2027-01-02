# Changelog — Patient flow

## 2027-01-02 — Beds with no id are each counted

- **Fixed (clinical, H-002):** Every row with a blank id was merged into one bed, which understated the total and occupancy.
- **Not done or not verified:** A bed really listed twice with no id is now counted twice. No clinician has reviewed the change.

## 2027-01-02 — A bed listed twice counts once

- **Fixed:** a repeated row counted as another bed, and could hide a shortfall. The test fixtures had given every bed one id.
- **Not done or not verified:** ids that differ in capitals are still two beds.

## 2026-12-23 — A leaving time in the future is not "left" (AD-27)

- **Fixed (clinical, H-006, new):** a patient with a leaving time after now was shown as gone. The answer is Unknown.
- **Not done or not verified:** no clinician has reviewed this, and nothing calls the crate yet.

## 2026-12-21 — The module starts

- **Added:** the flow crate (`bed`: availability; `census`: counts, occupancy range and shortfall; `discharge`: readiness and wait). five hazards, none accepted or closed.
- **Not done or not verified:** storage, a bed board or discharge screen, a service, a UI, admission and transfer events, ward and speciality rules, infection isolation rules, links to patient administration or the record, any criteria or age limit as clinical content. No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
