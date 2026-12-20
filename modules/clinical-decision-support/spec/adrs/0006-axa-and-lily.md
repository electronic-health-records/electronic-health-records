# 0006. Use axa around Axum, and the Lily Design System in the UI

Status: accepted 2026-12-20; the maintainer asked for both. Replaces the part of
[0001](0001-follow-electronic-health-records.md) that left axa out.

**Context.** The service had its own middleware, problem documents, version check and shutdown, and the UI its own
controls and colours. electronic-health-records uses shared packages for all of these.

**Decision.** The service takes its middleware, problems, version negotiation, health routes, logs and shutdown from axa,
with the features `problem` and `versioning` only. axa's settings are fixed in code, because its defaults outside
production let pages of any origin read the service. The UI's controls come from `@lilydesignsystem/svelte-headless` and
its look from Lily's `light` and `dark` themes, chosen by the device's setting with no script. The engine uses neither.

**Consequences.** Less code here, and the same behaviour as the sister project. An axa or Lily release can change what is
seen, so the route tests and axe run on every update. A CDS Hooks client that runs in a browser cannot call the service
until its origin is allowed (CH-1).
