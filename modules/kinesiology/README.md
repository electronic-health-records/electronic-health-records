# Kinesiology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [kinesiology-measures-with-rust](kinesiology-measures-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A joint that hurt too much to test is easily written down as nothing found, and an exercise that is right for most people can undo an operation. This module holds both rules: two sides are compared only when both were measured in the same way, and a restriction holds until a named person lifts it, whatever its review date.

## Run

```sh
(cd kinesiology-measures-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
