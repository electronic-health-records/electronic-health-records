# Physical therapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [physical-therapy-safety-with-rust](physical-therapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Treatment by hand or exercise can harm somebody whose pain comes from a break, an infection or pressure on a nerve, and somebody can fall because the help that was enough yesterday is not enough today. Both come from a blank that was read as fine: a warning sign that nobody asked about, or an assessment from before the fall. This module holds both rules: no warning sign is said only when every one was asked about lately, and what help somebody needs is Unknown as soon as something has happened since.

## Run

```sh
(cd physical-therapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
