# clinical-decision-support-news2

The National Early Warning Score (NEWS) 2, explained parameter by parameter. Pure and deterministic; its only dependency
is serde. Not for clinical use.

```rust
use clinical_decision_support_news2::{Observations, score};

let result = score(&Observations { age_years: Some(40), pulse: Some(140.0), ..Observations::default() });
assert_eq!(result.total, None);       // not everything was recorded
assert_eq!(result.at_least, Some(3)); // but it cannot be lower than this
```

Show `LIMITS` and `SOURCE_CITATION` wherever the score is shown. NEWS2 is the work of the Royal College of Physicians:
[third-party material](../spec/17-references.md#third-party-material).

Specification: [spec/index.md](spec/index.md).
