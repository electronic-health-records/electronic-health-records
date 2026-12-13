# ADR 0011: A country's rules are a pack of data, never code

**Status:** Proposed (2026-10-30); a first slice built; not confirmed by the maintainer.

## Context

The core must not assume one country (the equity rule), and a deployer's configuration must stay separate from the manufacturer's software.

## Decision

A country's rules live in `packs/<id>/` as TOML and CSV, strictly parsed, loaded only with passing test vectors. A rule that needs an algorithm names one from a closed set in the code. The same mechanism is proposed for specialty packs ([care settings §8](../care-settings.md)).

## Consequences

A pack can be reviewed by someone who is not a programmer. Only the phone calling code and the Australian IHI rule are built. OQ-OS5 and OQ-OS6 are open.

## Source

[Interoperability, "Pack mechanism"](../interoperability/index.md); [open questions](../16-open-questions.md).
