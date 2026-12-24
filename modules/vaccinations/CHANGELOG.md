# Changelog — Vaccinations

## 2026-12-24 — The module starts

- **Added:** the safety crate: `schedule` (which doses count, and the next one), `screen` (the questions before a dose), `vial` (may this vial be used) and `trace` (who had a withdrawn batch). Seven hazards, none accepted or closed.
- **Not done or not verified:** any vaccine, schedule, interval, question or limit (the caller supplies each with its source), the spacing between different courses (two live vaccines, say), a vaccination record or its storage, appointments and invitations, stock, consent, adverse events, codes for vaccines, reporting to a registry, a service, a UI. The record itself still stores no immunisations (RC-5 in the root backlog). No clinician has reviewed anything. Not for clinical use.
