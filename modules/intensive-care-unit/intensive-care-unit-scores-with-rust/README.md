# intensive-care-unit-scores

Intensive care unit scores as a pure Rust library: the original SOFA score, the CAM-ICU delirium screen with RASS, the ICU Liberation bundle record, and the rule that a device reading is not a charted value. No IO, no clock, no randomness.

**NOT FOR CLINICAL USE. No clinician has reviewed any threshold or rule here.** Not published (ICU-OQ-1).

```rust
use intensive_care_unit_scores::sofa::{SofaInput, score};

// Only the nervous system is known: no total, and a floor.
let s = score(&SofaInput { glasgow_coma_scale: Some(7), ..SofaInput::default() });
assert_eq!(s.total, None);
assert_eq!(s.at_least, 3);
```

What it does and does not do: [spec](spec/index.md). The module around it: [../README.md](../README.md).

```sh
cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
```
