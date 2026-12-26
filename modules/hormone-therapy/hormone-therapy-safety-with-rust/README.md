# hormone-therapy-safety

Some hormones do harm when they are taken alone, and a hormone level means nothing when the blood was taken at the wrong hour after a dose. Both look right on a screen: the hormone is on the list, and the level is a number. This module holds both rules: a hormone without its companion is told, and a sample is usable only when the time of the dose and of the last change of dose are known.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
