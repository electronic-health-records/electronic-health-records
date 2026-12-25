# cardiology-safety

A blood test taken too soon after chest pain can be steady and mean nothing, and a medicine stopped for a small operation can block a new stent. This module holds both rules: steady is told only when the samples were taken late enough and far enough apart, and a medicine is past its time only when every stent is.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
