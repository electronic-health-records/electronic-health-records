# Endocrinology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [endocrinology-safety-with-rust](endocrinology-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A meter that shows a word because the glucose is too high to measure has not failed, and a body that has had steroid medicine for long can stop making its own. This module holds both rules: a low reading stays open until a later one is not low, and somebody who may depend on steroids is told, also when the treatment has ended.

## Run

```sh
(cd endocrinology-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
