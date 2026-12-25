# Otolaryngology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [otolaryngology-safety-with-rust](otolaryngology-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Somebody who breathes only through an opening in the neck gets no air from a mask on the face, and an ear that answers to no sound has no number to write down. This module holds both rules: an opening that is the only way stays so in the record until a person sorts out what contradicts it, and silence at the loudest sound is a loss, not a blank.

## Run

```sh
(cd otolaryngology-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
