# patient-flow

A bed board is only as good as its last update. This module starts with the rules that need no database: a bed is available only when it is known to be free, recently; a census gives occupancy as a range when some beds are not known; a shortfall of beds is a range for the same reason; and a patient is ready for discharge only when every criterion is recorded, with the wait unknown rather than zero when the time was not recorded.

**NOT FOR CLINICAL USE.** Not published (`publish = false`). See the module's [README](../README.md) and [specification](../spec/index.md).

```sh
cargo test
```
