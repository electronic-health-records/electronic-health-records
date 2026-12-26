# Occupational therapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [occupational-therapy-safety-with-rust](occupational-therapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

People go home to a bed that was ordered and never came, or to a hoist that nobody showed their family how to use, and a splint left on too long makes a sore that nobody sees because it is under the splint. This module holds both rules: a home is ready only when somebody saw each thing there and showed how it is used, and a splint may stay on only while somebody has looked at the skin in time.

## Run

```sh
(cd occupational-therapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
