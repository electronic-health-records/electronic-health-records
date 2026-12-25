# Physiology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [physiology-measures-with-rust](physiology-measures-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A number on a screen looks true. A probe that slipped, a unit that was swapped and a reading from yesterday all look like the patient, and one reading taken lying down says nothing of what happens when somebody stands. This module holds both rules: a measurement is used only when it is possible, in the right unit and of now, and a fall on standing is ruled out only by readings taken standing for long enough.

## Run

```sh
(cd physiology-measures-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
