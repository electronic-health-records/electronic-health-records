# Care Pathway

> **In this repository** (copied from another repository, 2026-12-21): some things this document names are not here: the shared `agents/share/*` documents, the authentication entity, the link graph and the sibling entities. [What is present, and what the service does without the rest](spec/this-repository.md).

A module of the electronic-health-records repository: a **registry of clinical care pathways** (NICE-style guidelines, hospital and trust pathways, integrated care pathways) with explainable duplicate matching. It records *which* pathways exist and how they are identified, not the pathway content, and it does not run a pathway for a patient.

**NOT FOR CLINICAL USE. No clinician has reviewed any matching weight, threshold or rule here.** Standalone: the record does not call it. It was copied from the author's `main-x-service` repository (`care-pathway`) on 2026-12-21 and integrated; see the [CHANGELOG](CHANGELOG.md).

| What | Where |
| --- | --- |
| Matcher: pure Rust library, the `CarePathway` type and the matching engine | [care-pathway-matcher-with-rust](care-pathway-matcher-with-rust/README.md) |
| Service: Axum and `axa`, REST, PostgreSQL | [care-pathway-service-with-rust](care-pathway-service-with-rust/README.md) |
| UI: SvelteKit, Svelte 5 | [care-pathway-ui-with-svelte](care-pathway-ui-with-svelte/README.md) |
| Three vendored libraries the service needs: `EntityRef`, keyed integrity MACs, PASETO verification | [entity-ref-with-rust](entity-ref-with-rust), [integrity-mac-with-rust](integrity-mac-with-rust), [authentication-verifier-with-rust](authentication-verifier-with-rust) |
| Specification (the whole entity) | [spec/index.md](spec/index.md) |
| Agent notes | [agents/](agents/) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Run

```sh
(cd care-pathway-matcher-with-rust && cargo test)
(cd care-pathway-service-with-rust && cargo test)      # the database suites are ignored without PostgreSQL
(cd care-pathway-ui-with-svelte && pnpm install && pnpm test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
