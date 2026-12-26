# Radiotherapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [radiotherapy-safety-with-rust](radiotherapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A course of radiotherapy is many small doses, so the ways to go wrong are to give one too many, two too close, or one to last week's plan; and a part of the body that was treated years ago, elsewhere, cannot take the same dose again. This module holds both rules: the next treatment is counted against the plan in force, and earlier radiation that nobody asked about is Unknown and never "none".

## Run

```sh
(cd radiotherapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
