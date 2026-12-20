# CDS Hooks and FHIR

Target: CDS Hooks **2.0.1** (STU 2 Release 2, the current published version on 2026-12-20) with FHIR **R4**. A 3.0.0 ballot
exists; do not build to it yet.

- `summary` is **under** 140 characters; `indicator` is `info`, `warning` or `critical`.
- If there are `suggestions`, `selectionBehavior` is required. Each override reason needs a `display`.
- A prefetch key the client could not fill is **absent** (answer 412); `null` means it looked and found nothing.
- An optional field with no value is left out, never `null` or empty.
- `hookInstance` is a UUID. `systemActions` may be applied without a person, so this project sends none.
- A card that is ignored sends no feedback. Do not count silence as acceptance.
- Feedback may arrive more than once for one card.
