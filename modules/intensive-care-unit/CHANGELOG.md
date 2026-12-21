# Changelog

Entries for this module are in the [repository changelog](../../CHANGELOG.md), each with what was not done or run.

## 2026-12-21 - A service and a UI

- **Added:** `intensive-care-unit-service-with-rust` (Axum and `axa`, stateless, loopback only, 16 tests) and `intensive-care-unit-ui-with-svelte` (SvelteKit 3, Lily Design System; SOFA, CAM-ICU and bundle forms; 12 unit and 9 browser tests in light and dark). Two more hazards (H-010, H-011). The scores crate counts a blank reason that arrives through serde as unrecorded.
- **Not done:** sign-in, storage, a flowsheet screen, translations, a container image, an OpenAPI document; no person has used the screens; no clinician reviewed anything.

## 2026-12-21 - Added

- The scores crate (0.1.0, not published), the specification, nine hazards (none accepted or closed) and the backlog. Not for clinical use.
