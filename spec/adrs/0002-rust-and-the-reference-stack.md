# ADR 0002: Rust, Axum and axa, from a reference project

**Status:** In force (as built); recorded after the fact.

## Context

The project needed a stack on day one (2026-10-20).

## Decision

The service is Rust on Axum with `axa` (the shared service plumbing), the UI SvelteKit, the database PostgreSQL, in one repository, all **copied from the maintainer's project-portfolio-management**, with its working rules ([plan.md §2](../../plan.md)).

## Consequences

One maintainer's known stack, tests and rules from the first commit. The rules that follow from Rust are written as lints and gates ([Rust patterns](../../docs/learning/rust-healthcare.md)). `axa` is upgraded only from crates.io releases. **Not recorded:** a comparison with other languages or frameworks; the reason given in the plan is reuse, and any claim that Rust was chosen for safety would be a reason written later.

## Source

[plan.md §2](../../plan.md); [architecture](../08-architecture.md).
