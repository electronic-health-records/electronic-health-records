# Anaesthetics

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [anaesthetics-safety-with-rust](anaesthetics-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Two things go wrong because nobody has the whole answer. Somebody "has fasted" because nobody asked about the tea, and a surgeon and an anaesthetist each give a safe dose of local anaesthetic that together is not. This module holds both rules: a kind of food or drink that nobody asked about is Unknown, and one total counts what everyone gave.

## Run

```sh
(cd anaesthetics-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
