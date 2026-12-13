# ADR 0010: Staff sign in through OIDC; Keycloak is the one built

**Status:** In force since 2026-10-20.

## Context

Staff sign-in must use the deployer's identity provider, with multi-factor authentication.

## Decision

Staff authenticate with OIDC. Keycloak is built: the service verifies its access tokens directly. Other providers (Entra ID, the NHS's CIS2) are planned through the same route.

## Consequences

Local development and the tutorials run a Keycloak container. Its clock must match the host's, or tokens look expired (`AGENTS.md`). SMART on FHIR's authorization server is not decided (OQ-3).

## Source

[plan.md §6.4](../../plan.md); [Keycloak](../../operations/keycloak/README.md).
