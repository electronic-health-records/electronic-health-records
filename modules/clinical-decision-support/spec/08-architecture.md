## 8. Architecture

One direction: UI → service → engine → NEWS2. NEWS2 is a crate of its own, so that another program can use the score without the
rest. The engine knows no web, clock or FHIR; the service knows no clinical thresholds; the UI
knows neither.

1. A client posts a hook with prefetched FHIR.
2. The service checks the hook, the context and that every resource is about that patient.
3. It turns FHIR into the engine's types, keeping the reason for everything it could not use.
4. The engine answers with an explanation.
5. The service words that as cards. It stores nothing about the patient.

axa supplies the plumbing around the routes, and Lily the UI's controls and themes
([ADR 0006](adrs/0006-axa-and-lily.md)).

Planned: authentication in front of the hooks (SE-1), a store for feedback and audit (PS-1), and a licensed drug knowledge
service beside the engine (KN-4).
