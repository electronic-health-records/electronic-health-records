# Changelog — Histology

## 2026-12-25 - The word "unknown" is not an answer

- **Fixed (clinical):** a container whose label and request both say "unknown" was accepted as the same, and parts whose case is "unknown" led back to one specimen. Neither is a match (H-001, H-002).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.

## 2026-12-24 — The module starts

- **Added:** `histology-tracking` (`trace`: the problems in a set of specimens, blocks and slides, and the specimen a part came from; `receive`: a container against its request). Three hazards, none accepted or closed.
- **Not done or not verified:** printing labels, barcodes, stains, fixation times, a laboratory system interface, storage and disposal of tissue, consent to keep tissue; storage, a service and a UI. No clinician has reviewed anything and no source was read. Not for clinical use.
