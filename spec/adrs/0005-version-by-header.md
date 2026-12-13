# ADR 0005: The API is versioned by a header, never by the path

**Status:** In force.

## Context

An API that will change needs a way to version it.

## Decision

The REST API is at the unversioned `/api` and versioned by the `Accepts-version` request header. No route has a `/v1` segment. Until a second version exists the header is not read; a version the server does not know will be refused.

## Consequences

One route has one policy entry, one census row and one audit `resource_ref` whatever its version. A client must send the header once there are two versions. FHIR keeps its own release in the path (`/fhir/R4`), as FHIR expects.

## Source

[API surface, "API versioning"](../09-api-surface.md).
