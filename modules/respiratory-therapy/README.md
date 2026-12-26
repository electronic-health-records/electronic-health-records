# Respiratory therapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [respiratory-therapy-safety-with-rust](respiratory-therapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Too little oxygen harms everybody and too much harms some, so a saturation means nothing without the range that was prescribed for this person and what they were breathing. And a cylinder that was half full at the start is empty in the lift. This module holds both rules: a reading is Within only against a prescribed range, and a cylinder is long enough only when somebody read its gauge and its flow.

## Run

```sh
(cd respiratory-therapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
