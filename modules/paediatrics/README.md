# Paediatrics

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [paediatrics-safety-with-rust](paediatrics-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A child's doses depend on weight and a child's normal ranges depend on age, so a missing or old weight, or a wrong age band, is a direct route to harm. This module starts with three rules that need no database: a weight-based dose with a ceiling that refuses a missing or old weight, a new weight compared with the last one, and the choice of a chart by age that never guesses. It also names the gap in the intensive care unit module, which is adult only.

## Run

```sh
(cd paediatrics-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
