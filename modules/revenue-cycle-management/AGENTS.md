# AGENTS.md — Revenue cycle management

Pure Rust library, published as `revenue-cycle-management`. Read [`spec/index.md`](spec/index.md) first.

- **Standalone**: the electronic health record does not depend on it, and billing stays out of the record's 1.0 scope
  ([`../../spec/02-scope.md`](../../spec/02-scope.md), OQ-PP4). Do not add a dependency in either direction without that decision.
- Its users here are [`../revenue-cycle-management-service/revenue-cycle-management-service-with-rust`](../revenue-cycle-management-service/revenue-cycle-management-service-with-rust/AGENTS.md) and, through it, [`../revenue-cycle-management-ui-with-svelte`](../revenue-cycle-management-ui-with-svelte/AGENTS.md).
  Web code goes there, never in this crate.
- **Pure**: no IO, clock, randomness or floating point. The dependencies are serde and thiserror; keep it that way.
- **Neutral**: no payer's rule, price or code in `src/`. CPT and SNOMED CT content is licensed; tests use made-up codes.
- **Missing is not zero**: list it, or return `None`. Money is never compared or added across currencies.
- A change of behaviour edits the spec, the code and a test in one commit.
- Gates: `scripts/gates/rcm-fmt.sh`, `rcm-clippy.sh`, `rcm-test.sh` and `rcm-doc.sh`, or `EHR_CI_ONLY=rcm sh scripts/ci-local.sh --fast`.
- Publishing cannot be undone, only yanked: ask the maintainer first.
