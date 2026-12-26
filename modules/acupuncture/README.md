# Acupuncture

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [acupuncture-safety-with-rust](acupuncture-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

The harm that acupuncture does is mostly plain: a needle left in when the person gets up, and a needle put where this person should not have one. Both happen when nobody counted or nobody asked. This module holds both rules: all out is said only when the count agrees at every place, and nothing against a plan is said only when every condition in the table was asked about. It says nothing about whether acupuncture works.

## Run

```sh
(cd acupuncture-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
