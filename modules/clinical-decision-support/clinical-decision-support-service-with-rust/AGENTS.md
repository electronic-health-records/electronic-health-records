# AGENTS.md — Service

Read [`spec/index.md`](spec/index.md) and the [API surface](../spec/09-api-surface.md) first.

- **Prefetch only.** It never calls a FHIR server. Do not start reading `fhirAuthorization` without SE-1 and SE-4.
- **Check the patient.** Every resource must refer to `context.patientId`, or the request is 422.
- **412** when prefetch data was not supplied, or is only part of an allergy list; `null` means "looked, found nothing".
- A new service needs: an entry in `services::all`, an entry in `knowledge::all`, a hazard, and tests through the route.
- `services::call` takes the time as an argument; only `app.rs` reads the clock.
- axa's settings are fixed in `app::plumbing`. Do not read them from the environment: its default allows any origin.
- Not built: authentication, TLS, audit, metrics, a database, a container image, an OpenAPI document.
