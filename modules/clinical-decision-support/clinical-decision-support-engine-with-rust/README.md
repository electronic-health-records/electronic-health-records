# clinical-decision-support-engine

Explainable clinical decision support rules. NEWS2 comes from [its own crate](../clinical-decision-support-news2-with-rust/README.md). Pure and deterministic. Not for clinical use.

```sh
cargo run -- news2 observations.json   # the score, or why there is none, as JSON
cargo run -- rule ../knowledge/example-analyte.json facts.json
cargo test
```

```rust
use clinical_decision_support_engine::news2::{Observations, score};

let result = score(&Observations { age_years: Some(40), pulse: Some(140.0), ..Observations::default() });
assert_eq!(result.total, None);       // not everything was recorded
assert_eq!(result.at_least, Some(3)); // but it cannot be lower than this
```

Specification: [spec/index.md](spec/index.md).
