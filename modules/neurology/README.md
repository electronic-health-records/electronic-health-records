# Neurology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [neurology-safety-with-rust](neurology-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

After a stroke, treatment depends on when it began, and the time somebody was found is often written as if it were that. A coma scale is often recorded for somebody whose eyes are swollen shut or who has a tube in the throat, and a total then says something false. This module holds both rules: the window runs from when the person was last known well, and a scale with a part that could not be tested has no total.

## Run

```sh
(cd neurology-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
