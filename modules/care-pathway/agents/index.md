# AGENTS directory — Care Pathway Entity

> **In this repository** (copied from another repository, 2026-12-21): some things this document names are not here: the shared `agents/share/*` documents, the authentication entity, the link graph and the sibling entities. [What is present, and what the service does without the rest](../spec/this-repository.md).

Entity-level reference documentation for the care-pathway trio:
service crate + matcher crate + front-end.

## Documents in this directory

| Document | Description |
|---|---|
| [spec-driven-development.md](spec-driven-development.md) | SDD discipline at entity level — authority model, three-part PRs, section mapping |
| [subprojects.md](subprojects.md) | The trio — responsibilities, dependency direction, how to run each |
| [models.md](models.md) | Domain model reference — the `CarePathway` DTO and its persistence |
| [matching.md](matching.md) | Matching algorithm reference — weights, components, deterministic rules |
| [restful.md](restful.md) | REST API + front-end consumption + matcher library API |
| [testing.md](testing.md) | Testing strategy across the trio |

## Subproject docs

| Subproject | Spec | Agent guide | Detailed guides |
|---|---|---|---|
| [care-pathway-service-with-rust](../care-pathway-service-with-rust/) | [spec/index.md](../care-pathway-service-with-rust/spec/index.md) | [AGENTS.md](../care-pathway-service-with-rust/AGENTS.md) | — (thin; see entity spec §13 T-1) |
| [care-pathway-matcher-with-rust](../care-pathway-matcher-with-rust/) | [spec/index.md](../care-pathway-matcher-with-rust/spec/index.md) | [AGENTS.md](../care-pathway-matcher-with-rust/AGENTS.md) | [agents/](../care-pathway-matcher-with-rust/agents/index.md) (algorithm, normalization, SDD, testing) |
| [care-pathway-ui-with-svelte](../care-pathway-ui-with-svelte/) | [spec/index.md](../care-pathway-ui-with-svelte/spec/index.md) | [AGENTS.md](../care-pathway-ui-with-svelte/AGENTS.md) | — (thin) |

## Shared documents (original repository)

The shared reference docs lived at the original repository's root under `agents/share/`. **They are not in this repository**; the list shows what they were.

| Document | Description |
|---|---|
| overview.md | High-level project overview |
| architecture.md | Layered architecture |
| rust-axum-stack.md | Dependency stack |
| axa.md | axa framework conventions |
| match-search-merge.md | Match / search / merge workflows |
| dataflow.md | Create / search / merge data flows |
| privacy.md | Masking, GDPR, consent |
| auditability.md | Audit logging and event streaming |
| availability.md | Health checks, scaling |
| observability.md | Tracing + OpenTelemetry |
| restful.md | REST API conventions |
| postgresql.md | PostgreSQL setup |
| locales.md | i18n & l10n |
| compliance-for-healthcare.md | HIPAA, NHS, GDPR, … |
| compliance-for-technology.md | ISO, GDPR, … |

## See also

- [`../spec/index.md`](../spec/index.md) — entity-level living spec
  (source of truth for the cross-subproject contract)
- [`../AGENTS.md`](../AGENTS.md) — this module's agent entry point
- [`../spec/this-repository.md`](../spec/this-repository.md) — what is and is not here
