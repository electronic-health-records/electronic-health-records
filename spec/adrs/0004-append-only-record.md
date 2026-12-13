# ADR 0004: The clinical record and the audit trail are append-only, held by the database

**Status:** In force.

## Context

A clinical record must show what was known and by whom at any time, in a complaint, an inquest or a court.

## Decision

A change writes a new version; a "delete" is a version marked entered in error. `audit_events` and other record tables have triggers that refuse `UPDATE`, `DELETE` and `TRUNCATE`. Migrations have no down files, and `db down` and `db reset` are refused outside development and test.

## Consequences

History and "as seen at time T" come from the data. Storage only grows (retention is a deployer's workflow, [retention schedule](../../governance/retention-schedule.md)). Lawful erasure, where it applies, cannot be a SQL delete and is not built.

## Source

[plan.md §6.2](../../plan.md); [persistence](../10-persistence.md); `AGENTS.md`.
