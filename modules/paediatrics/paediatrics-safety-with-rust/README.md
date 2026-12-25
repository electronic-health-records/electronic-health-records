# paediatrics-safety

A child's doses depend on weight and a child's normal ranges depend on age, so a missing or old weight, or a wrong age band, is a direct route to harm. This module starts with three rules that need no database: a weight-based dose with a ceiling that refuses a missing or old weight, a new weight compared with the last one, and the choice of a chart by age that never guesses. It also names the gap in the intensive care unit module, which is adult only.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
