# 0005. Loopback only until callers are authenticated

Status: proposed 2026-12-20; written by an AI agent and not yet confirmed by the maintainer.

**Context.** CDS Hooks expects signed tokens from known clients. That is not built.

**Decision.** Refuse to start on any address but loopback, with no setting to override it.

**Consequences.** The service cannot be deployed by accident, and no container image is offered yet.
