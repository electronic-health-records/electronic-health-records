# ADR 0012: Absent evidence is null with a reason, never zero

**Status:** In force.

## Context

A missing value read as zero, "no" or "none" is a clinical statement nobody made.

## Decision

Absent evidence is `null` with a reason. A missing field blocks an automatic patient link and never counts as agreement. An empty list says that it is not "none".

## Consequences

Every type, API answer and screen has to carry "not recorded" as its own state, which costs code everywhere. The matcher renormalizes its score over the fields both records carry.

## Source

[plan.md §2.3](../../plan.md); `AGENTS.md`; [Rust patterns, 1](../../docs/learning/rust-healthcare.md).
