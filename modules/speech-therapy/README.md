# Speech therapy

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [speech-therapy-safety-with-rust](speech-therapy-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Somebody who coughs on water can choke on dinner, and after a stroke a person can say "yes" and mean "no". Both are taken for granted when nothing seems wrong: one good sip while half asleep, or a nod to a question that anybody would nod to. This module holds both rules: no sign of trouble is said only after enough tries that somebody watched, and a yes and a no are relied on only when questions of both kinds were answered rightly not long ago.

## Run

```sh
(cd speech-therapy-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
