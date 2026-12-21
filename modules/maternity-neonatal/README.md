# Maternity and neonatal

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [maternity-observations-with-rust](maternity-observations-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A woman or a newborn can deteriorate quickly and the signs are easy to miss on a chart. This module starts with the rule that needs no database: a banded early-warning chart, as data, scored from observations, that says "unknown" for a missing observation and refuses a chart that has a gap in it.

## Run

```sh
(cd maternity-observations-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
