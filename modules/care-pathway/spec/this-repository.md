# What is in this repository, and what is not

Care Pathway was written as one entity of a larger family of services (the "Main X Index"), in another repository. It was copied here on 2026-12-21 as a standalone module. Its documents still use the family's words. This page says which of those things exist here and what the service does without them. It is the answer to task CP-4.

## Present

- **The matcher, the service and the UI** (the three `care-pathway-*` directories), and three vendored libraries: `entity-ref` (a typed reference to a record in another service), `integrity-mac` (keyed MACs for the audit chain) and `authentication-verifier` (offline PASETO v4.public and optional Keycloak token checks).
- **Everything the service does by itself:** CRUD, search, duplicate checks, merge, masking, the audited export, the audit chain, time-based analysis, and the durable event outbox (in memory, or a transactional outbox).
- **Authentication enforcement exists but is off by default.** It is switched on with `CARE_PATHWAY_REQUIRE_AUTH`; with it off, the API is open. Hazard H-005 depends on it being on.

## Not present

| Named in the documents | What it is | What the service does without it |
| --- | --- | --- |
| `agents/share/*` (shared reference documents such as `authentication-sessions.md`, `event-bus.md`, `time-based-analysis.md`, `compliance-for-healthcare.md`, `runbooks/*`) | The family's shared documents, in the original repository | Nothing: they are documents. A reference to one is a reference to the original repository, and the claim it supports is not verified here. |
| The **authentication entity** and its single sign-on (magic link, cookie session, session-to-PASETO exchange) | The service that issues the tokens | The service verifies PASETO tokens offline against keys it is given (`CARE_PATHWAY_PASETO_KEYS` or a keys URL). With no issuer, there are no tokens to verify. The UI's sign-in (`AUTH_API_URL`) has nothing to call. This is CP-6. |
| The **link graph** (an aggregator of links between entities) | A neighbour index in the family | Links are kept in this service (`continues_as`); nothing reads them from a graph. |
| **Other entities** (person, organization, patient flow, case, inpatient stay) | Sibling services | A `pid` or `EntityRef` that points at one cannot be resolved here. A stitched journey (`GET /api/instances/{pid}/journey`) fetches each far leg from a URL an operator sets in `CARE_PATHWAY_JOURNEY_URL_<TYPE>`; with none set, the leg is reported as `not_configured` and the combined figures are withheld. |
| An **event bus broker** | A durable broker the outbox relays to | Events stay in memory or in the outbox table. The `fluvio` feature (off by default, not built here) is the broker sink. |
| The family's **central OTLP and monitoring** pipeline | Observability | Prometheus metrics are served by the service itself. |

## How to read the other documents

- A sentence about "the Main X Index", "the family", "the person entity" or "the authentication entity" describes the original repository's design.
- A path under `agents/share/` is a document that is not here.
- The `mxi` names (`__Host-mxi_session`, `mxi/care-pathway-service/...` in the integrity key domains) are the original names. They are part of the key domains and cookie names, so renaming them would change behaviour; they have not been renamed.
- The hazard log, `tasks.md` and `CHANGELOG.md` of this module are the record of what was verified here.
