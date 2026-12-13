# ADR 0014: openEHR is not the persistence model for 1.0

**Status:** In force (to revisit at M6).

## Context

openEHR is a mature model for clinical records, and some national programmes use it.

## Decision

FHIR is the one canonical model; openEHR's versioning and archetypes are studied for ideas, not used as storage.

## Consequences

A smaller team needs one model. A deployer that requires openEHR would need a mapping, which is not built.

## Source

[plan.md §4](../../plan.md): "One canonical model (FHIR) keeps the team small. Revisit at M6."
