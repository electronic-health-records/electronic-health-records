# 0002. Speak CDS Hooks 2.0 with FHIR R4

Status: proposed 2026-12-20; written by an AI agent and not yet confirmed by the maintainer.

**Context.** Decision support must reach the clinician inside another system. electronic-health-records plans to be a CDS Hooks 2.0 client.

**Decision.** Offer services through CDS Hooks 2.0.1. Use prefetch only; never call the FHIR server.

**Consequences.** Any conforming client can use it. No access token is handled. A client that cannot prefetch is answered 412.
