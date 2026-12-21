# laboratory-results

A result is only as safe as the answer to "is it normal?". This module starts with two rules that need no database: a flag for a result against a reference range, and a delta check against an earlier result. Both say "unknown" when they do not know; neither ever reads a missing value, a different unit or a missing range as normal.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
