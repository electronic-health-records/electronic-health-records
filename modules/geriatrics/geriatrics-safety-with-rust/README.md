# geriatrics-safety

An older person falls because their blood pressure drops when they stand, and because several medicines that are each harmless together make them drowsy or confused. Both are missed in the same way: nobody measured, or one medicine was not on the list, and the blank was read as fine. This module holds both rules: no fall in pressure is said only after somebody stood long enough, and a medicine that the table does not hold is Unknown, never nought.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
