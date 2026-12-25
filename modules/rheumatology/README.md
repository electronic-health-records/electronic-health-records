# Rheumatology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [rheumatology-safety-with-rust](rheumatology-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A medicine that is taken once a week kills when it is taken every day, and the harm it does to blood or liver shows only in tests that somebody has to look at. This module holds both rules: a dose, or an order, that comes too soon after the last is told, and the latest test counts, not the latest good one.

## Run

```sh
(cd rheumatology-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
