# Immunotherapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [immunotherapy-safety-with-rust](immunotherapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Immunotherapy can turn the body against itself months after the last dose, when nobody thinks of it any more and the symptom is treated as an infection; and an injection against an allergy can set off a severe reaction just after the person has gone home. This module holds both rules: a symptom long after the last dose may still be due to it, and nobody may leave until the whole wait is over and somebody has looked.

## Run

```sh
(cd immunotherapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
