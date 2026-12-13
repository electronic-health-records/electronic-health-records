# ADR 0007: Rules that need no database live in a domain crate

**Status:** In force since 2026-11-17.

## Context

Every edit rebuilt the rules with the routes and stores, and the rules' tests needed the service built.

## Decision

`electronic-patient-record-domain` holds the rules that are plain functions of their inputs (policy, consent, packs, the clock and others). It depends on no database, web framework or async runtime, and never on the service.

## Consequences

An edit to a route no longer rebuilds the rules; `cargo test -p electronic-patient-record-domain` runs without Postgres. Not split yet: `interop`, `audit`, `metrics` and the stores.

## Source

[Architecture, "Two crates in the service"](../08-architecture.md).
