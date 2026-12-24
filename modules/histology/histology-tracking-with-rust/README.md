# histology-tracking

A slide read for the wrong patient is a wrong diagnosis for two people. This module holds the two rules that keep a specimen, its blocks and its slides together: every part must lead back to one specimen of its own case, and a container is accepted only when everything the laboratory compares is there and the same. A broken trail is "not known", never a best guess.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
