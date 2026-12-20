# 0004. Simple rules are data

Status: proposed 2026-12-20; written by an AI agent and not yet confirmed by the maintainer.

**Context.** Clinicians should be able to read and review a rule. CQL is the standard, and large; its engines are mostly Java.

**Decision.** A small JSON format with five conditions. Scores that need more are code in the engine. Whether to adopt CQL stays open (OQ-7).

**Consequences.** Easy to review and test. Not interchangeable with other systems.
