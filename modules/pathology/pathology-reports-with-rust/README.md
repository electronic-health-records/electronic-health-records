# pathology-reports

A pathology report decides treatment, and it can be changed after somebody has acted on it. This module holds two rules: a report is complete only when each item its dataset asks for is recorded or said to be impossible to assess, and whoever read an older version is named until they have read the current one.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
