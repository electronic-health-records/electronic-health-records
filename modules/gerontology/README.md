# Gerontology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [gerontology-assessment-with-rust](gerontology-assessment-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

An older person is often assessed in part, and "as before" is often written by somebody who never knew before. This module holds two rules: a share of deficits always says how much of it was never asked, and a change in what somebody can do needs a known baseline. "No decline" is said only when each activity is known both then and now.

## Run

```sh
(cd gerontology-assessment-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
