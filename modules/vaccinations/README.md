# Vaccinations

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule or figure here.** It holds the UK routine childhood schedule, the questions before a dose and the storage range, copied from published documents that [the specification](spec/index.md) names with their licences. Milestone M0. The record uses it (RC-5): the service takes its rules and its schedule as a library.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [vaccination-safety-with-rust](vaccination-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A vaccination goes wrong when a gap in what is known is read as an answer: a dose nobody recorded, a question nobody asked, a vial whose cold chain nobody wrote down, a batch left blank. This module starts with the rules that need no database, and each says "unknown" when it does not know.

## Run

```sh
(cd vaccination-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
