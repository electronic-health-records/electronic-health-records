# Patient flow

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [patient-flow-with-rust](patient-flow-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A bed board is only as good as its last update. This module starts with the rules that need no database: a bed is available only when it is known to be free, recently; a census gives occupancy as a range when some beds are not known; a shortfall of beds is a range for the same reason; and a patient is ready for discharge only when every criterion is recorded, with the wait unknown rather than zero when the time was not recorded.

## Run

```sh
(cd patient-flow-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
