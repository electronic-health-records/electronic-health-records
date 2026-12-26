# Changelog — obstetrics-safety

## Unreleased — 2026-12-26 — Determine the blood loss level before rounding (AD-70)

- **Fixed (H-001, H-003)** The standalone obstetrics library sums known losses and estimates separately in decimal. The level no longer depends on entry order or display rounding.
- **Rust API change** `Lost.at_least_ml` and `Lost.estimated_ml` now use `Option<f64>`. Missing totals are null with `amount_error` explaining why. Ordinary numeric JSON is unchanged. A recorded zero remains zero.
- **Not verified** Synthetic inputs only. No clinical review or integration with the record. The calculation cannot recover precision already lost by a caller.

## 0.1.0 — 2026-12-25

- **Added:** `loss`: the blood lost, added up, with what was only estimated, what was never measured, and the level that it has reached; `due`: how far a pregnancy is, from the one agreed due date.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.
