# Cognitive behaviour therapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [cognitive-behaviour-therapy-safety-with-rust](cognitive-behaviour-therapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A course of talking therapy goes on for weeks, and the danger is in what one week did not say: the session where nobody asked about self-harm, and the person who stopped coming and whom nobody called. This module holds both rules: a session where nobody asked is Unknown and never "no", and sessions missed in a row are told until somebody has spoken to the person.

## Run

```sh
(cd cognitive-behaviour-therapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
