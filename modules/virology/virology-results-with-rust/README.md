# virology-results

"Not detected" is the most misread result in virology. Taken a few days after contact it rules nothing out, and a viral load under what the test can measure is not zero. This module holds both rules: a negative counts only after the window the caller supplies, and a load outside what a test can measure is compared only as far as it can be.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
