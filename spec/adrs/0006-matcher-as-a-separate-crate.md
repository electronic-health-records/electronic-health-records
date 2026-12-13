# ADR 0006: Patient matching is a separate, pure library, and its Patient is the API identity type

**Status:** In force.

## Context

Linking two records of the same person is the riskiest identity decision; it needs to be testable alone.

## Decision

The matcher is its own crate, published on crates.io, with no dependency on the service, a database or a web framework. Its `Patient` is the API's identity type: no adapter type is added; a change to identity changes the matcher and its spec.

## Consequences

The matching rules and their tests (including every-field explanations) run without Postgres. The service uses the published version, so a matcher change is released before the service takes it.

## Source

[plan.md §6.1](../../plan.md) ("the matcher depends on nothing in the workspace"); `AGENTS.md`; the [matcher](../../electronic-patient-record-matcher-with-rust/AGENTS.md).
