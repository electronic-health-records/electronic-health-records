# 0003. Unknown is not false

Status: proposed 2026-12-20; written by an AI agent and not yet confirmed by the maintainer.

**Context.** A missing blood pressure read as normal hides a sick patient.

**Decision.** Three-valued logic throughout, with a reason for each unknown. No defaults, no unit conversion, no rounding.

**Consequences.** Fewer scores, and more messages saying why there is none. The text must be short enough that people read it.
