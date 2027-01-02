# Changelog — Laboratory

## 2027-01-02 — A misspelt limit is not dropped

- **Fixed:** a range whose critical limit was misspelt was read without it, with no sign.
- **Not done or not verified:** other inputs of the crate still ignore unknown fields. No clinician has reviewed it.

## 2026-12-26 — Normal requires both ordinary limits (AD-50)

- **Fixed (clinical, H-001)** A one-sided range can still flag Low, High or a critical result. Otherwise the flag is Unknown, including at the lone ordinary limit.
- **Not verified** No clinician has reviewed this change. The record does not call this crate.

## 2026-12-23 — Critical limits alone are no reference range (AD-26)

- **Fixed (clinical, H-001):** with critical limits and no low or high limit, any value between them was flagged Normal. It is now Unknown, with the reason. A value that reaches a critical limit is still Critical.
- **Not done or not verified:** a range with only a low or only a high limit still calls everything on its other side Normal. No clinician has reviewed this, and nothing calls the crate yet. H-001's status is unchanged.

## 2026-12-21 — The module starts

- **Added:** the results crate (`interpret`: Normal, Low, High, CriticalLow, CriticalHigh or Unknown; `delta`: Within, Exceeded or NotComparable). four hazards, none accepted or closed.
- **Not done or not verified:** storage, orders, specimens, an analyser interface, HL7 v2 ORU, FHIR DiagnosticReport, units conversion, a service, a UI, reference ranges of any kind. No clinician has reviewed anything, and the hosted CI has not run. Not for clinical use.
