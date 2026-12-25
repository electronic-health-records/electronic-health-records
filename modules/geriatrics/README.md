# Geriatrics

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [geriatrics-safety-with-rust](geriatrics-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

An older person falls because their blood pressure drops when they stand, and because several medicines that are each harmless together make them drowsy or confused. Both are missed in the same way: nobody measured, or one medicine was not on the list, and the blank was read as fine. This module holds both rules: no fall in pressure is said only after somebody stood long enough, and a medicine that the table does not hold is Unknown, never nought.

## Run

```sh
(cd geriatrics-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
