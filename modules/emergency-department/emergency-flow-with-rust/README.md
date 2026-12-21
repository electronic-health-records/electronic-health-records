# emergency-flow

In an emergency department the patient nobody has looked at is the one at risk. This module starts with two rules that need no database: a time-to-treatment clock that says "unknown" when it cannot start, and a tracking-board order that never puts an untriaged patient last.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
