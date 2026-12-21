# Task management and handover

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule here, and no clinical content is built in.** Milestone M0. Standalone: the record does not call it.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [ward-tasks-with-rust](ward-tasks-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

A ward runs on tasks and handovers, and both fail quietly: a task with no due time looks on time, and a handover nobody acknowledged looks done. This module starts with the rules that need no database: a task workflow that is validated before use (states with a category, one initial state, work-in-progress limits, a reason for waiting), a due state that admits when it does not know, and a handover that is complete only when the named incoming person has acknowledged every item. The ideas come from the project-portfolio-management service next door in the author's repositories (workflow categories, work-in-progress limits, overdue counts that are unknown rather than zero, a blocked reason).

## Run

```sh
(cd ward-tasks-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
