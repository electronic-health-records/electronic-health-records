# ward-tasks

A ward runs on tasks and handovers, and both fail quietly: a task with no due time looks on time, and a handover nobody acknowledged looks done. This module starts with the rules that need no database: a task workflow that is validated before use (states with a category, one initial state, work-in-progress limits, a reason for waiting), a due state that admits when it does not know, and a handover that is complete only when the named incoming person has acknowledged every item. The ideas come from the project-portfolio-management service next door in the author's repositories (workflow categories, work-in-progress limits, overdue counts that are unknown rather than zero, a blocked reason).

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
