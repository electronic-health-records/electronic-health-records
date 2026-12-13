# ADR 0008: PostgreSQL is the one store

**Status:** In force (19 since 2026-12-05).

## Context

The record, the audit trail, the outbox and the search indexes need transactions together.

## Decision

One PostgreSQL database. A write and its audit row are one transaction; events leave through a transactional outbox. Only the current major version (19) is tested.

## Consequences

No second store to keep consistent. A database written by an older major version must be moved before 19 reads it. The planned generic `resource_version` model is not built: each kind of record has its own versioned table and `*_current` view.

## Source

[Persistence](../10-persistence.md); [plan.md §6.2](../../plan.md).
