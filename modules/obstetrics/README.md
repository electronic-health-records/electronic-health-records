# Obstetrics

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [obstetrics-safety-with-rust](obstetrics-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Blood loss after a birth is written down in pieces, some of them never measured, and nobody adds them up until it is late. A pregnancy often has two due dates, from the last period and from a scan, and each person counts from another. This module holds both rules: a running total that says what was never measured, and a length of pregnancy that is counted only from the one date that a named person agreed.

## Run

```sh
(cd obstetrics-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
