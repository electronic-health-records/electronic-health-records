# Neonatology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [neonatology-safety-with-rust](neonatology-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A baby born early who is judged by the days since birth looks behind, and a result that is safe on the third day can be dangerous on the first. This module holds both rules: an age is corrected only when the length of the pregnancy is known, and a limit is chosen by the hour, for every hour at which the baby may have been born.

## Run

```sh
(cd neonatology-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
