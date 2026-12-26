# Hormone therapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [hormone-therapy-safety-with-rust](hormone-therapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Some hormones do harm when they are taken alone, and a hormone level means nothing when the blood was taken at the wrong hour after a dose. Both look right on a screen: the hormone is on the list, and the level is a number. This module holds both rules: a hormone without its companion is told, and a sample is usable only when the time of the dose and of the last change of dose are known.

## Run

```sh
(cd hormone-therapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
