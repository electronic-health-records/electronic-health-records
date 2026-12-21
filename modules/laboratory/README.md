# Laboratory

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [laboratory-results-with-rust](laboratory-results-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A result is only as safe as the answer to "is it normal?". This module starts with two rules that need no database: a flag for a result against a reference range, and a delta check against an earlier result. Both say "unknown" when they do not know; neither ever reads a missing value, a different unit or a missing range as normal.

## Run

```sh
(cd laboratory-results-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
