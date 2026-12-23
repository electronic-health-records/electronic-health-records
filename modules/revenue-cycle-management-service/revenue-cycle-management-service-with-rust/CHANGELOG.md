# Changelog

## [Unreleased]

- **Fixed (AD-39):** a claim line may carry the `patient` of the charge it came from, and is refused with 422 when that is
  not the claim's patient.
- **Not done:** a line without one is accepted as before, and not checked: the caller has to send it. The UI's lines are
  typed by hand for the patient on the form, so it sends none.

## [0.1.0] - 2026-12-20

- **Added:** seven endpoints over the library, `axa`'s health endpoints, and a refusal to start in production.
- **Not done / not verified:** no sign-in, storage, audit, OpenAPI document or container image; no load test; not
  published to crates.io.
