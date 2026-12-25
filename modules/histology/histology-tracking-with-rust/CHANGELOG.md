# Changelog — histology-tracking

## Unreleased

- **Fixed (clinical, 2026-12-25):** a container whose label and request both say "unknown" was accepted as the same, and parts whose case is "unknown" led back to one specimen. Neither is a match (H-001, H-002).
- **Not done or not verified:** the list of words is short and English only. No clinician has reviewed it.

## 0.1.0 — 2026-12-24

- **Added:** `trace`: the problems in a set of specimens, blocks and slides, and the specimen a part came from; `receive`: a container against its request.
- **Not done or not verified:** no clinician has reviewed anything; no clinical content is built in. Not for clinical use.
