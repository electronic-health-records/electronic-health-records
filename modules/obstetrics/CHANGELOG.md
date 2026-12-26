# Changelog — Obstetrics

## 2026-12-26 — Determine the blood loss level before rounding (AD-70)

- **Fixed (H-001, H-003)** The standalone obstetrics library sums known losses and estimates separately in decimal. The level no longer depends on entry order or display rounding.
- **Rust API change** `Lost.at_least_ml` and `Lost.estimated_ml` now use `Option<f64>`. Missing totals are null with `amount_error` explaining why. Ordinary numeric JSON is unchanged. A recorded zero remains zero.
- **Not verified** Synthetic inputs only. No clinical review or integration with the record. The calculation cannot recover precision already lost by a caller.

## 2026-12-25 — The module starts

- **Added:** `obstetrics-safety` (`loss`: the blood lost, added up, with what was only estimated, what was never measured, and the level that it has reached; `due`: how far a pregnancy is, from the one agreed due date). Three hazards, none accepted or closed.
- **Not done or not verified:** any level of blood loss or what to do at it, the length of a pregnancy, how a due date is worked out or which one to agree, charts of labour, the baby's heartbeat, growth or movements, blood group and antibodies, medicines in pregnancy, early-warning charts for mother and baby (the maternity and neonatal module holds them), the newborn (the neonatology module), whether somebody may be pregnant (the gynaecology module); storage, a service, a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
