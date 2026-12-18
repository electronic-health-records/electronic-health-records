# electronic-health-record-matcher

Explainable patient identity matching. Pure, deterministic, symmetric.

```sh
cargo run -- a.json b.json   # prints the MatchResult as JSON
cargo test
```

```rust
use electronic_health_record_matcher::{MatchingEngine, Patient};
let result = MatchingEngine::default().compare(&a, &b);
// result.decision: AutoLink | Review | NonMatch; result.fields explains why
```

Not for clinical use. Thresholds are unvalidated. See [`spec/index.md`](https://github.com/electronic-health-records/electronic-health-records/blob/main/electronic-health-record-matcher-with-rust/spec/index.md).
