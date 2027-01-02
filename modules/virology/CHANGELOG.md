# Changelog — Virology

## 2027-01-02 — Unnamed tests and units are not compared

- **Fixed:** two loads with a blank unit or test were compared, and could read as fallen.\n- **Not done or not verified:** one test written two ways is still refused as two tests.

## 2026-12-24 — The module starts

- **Added:** `virology-results` (`detection`: what a test for a virus says, by the last contact and the window; `load`: the change between two viral loads, with results outside what the test can measure). Three hazards, none accepted or closed.
- **Not done or not verified:** any window or cut-off, serology and immunity, resistance, outbreak tracing, notification of the authorities, laboratory interfaces; storage, a service and a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
