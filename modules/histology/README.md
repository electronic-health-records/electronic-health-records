# Histology

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [histology-tracking-with-rust](histology-tracking-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A slide read for the wrong patient is a wrong diagnosis for two people. This module holds the two rules that keep a specimen, its blocks and its slides together: every part must lead back to one specimen of its own case, and a container is accepted only when everything the laboratory compares is there and the same. A broken trail is "not known", never a best guess.

## Run

```sh
(cd histology-tracking-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
