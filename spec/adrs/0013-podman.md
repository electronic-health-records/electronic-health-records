# ADR 0013: Podman, not Docker

**Status:** In force.

## Context

Development, tests and CI run containers.

## Decision

Every instruction, script and CI job uses Podman (`podman build`, `podman compose`), with files named `Containerfile` and `.containerignore`. The one exception is `.dockerignore`, a symlink kept because `podman compose` can hand off to `docker-compose`.

## Consequences

Contributors on Docker alone must install Podman. Some macOS set-ups need `DOCKER_HOST` pointed at Podman's socket (tutorial 2's troubleshooting). **Not recorded:** why Podman was chosen; this records the rule, not its reason.

## Source

`AGENTS.md`. See also [Containerization with Podman](../containerization-with-podman/index.md) and [project.md](../containerization-with-podman/project.md).
