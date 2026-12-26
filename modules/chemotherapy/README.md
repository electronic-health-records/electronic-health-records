# Chemotherapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [chemotherapy-safety-with-rust](chemotherapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A dose of chemotherapy is worked out from the size of the person, so an old weight or a slipped decimal point makes a wrong dose that looks like any other; and some of these medicines, safe in a vein, kill when they are given into the spine. This module holds both rules: an order agrees only with a dose worked out from a measure taken lately, and a way of giving that the table does not list is never allowed.

## Run

```sh
(cd chemotherapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
