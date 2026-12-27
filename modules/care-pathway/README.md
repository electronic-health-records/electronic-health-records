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

## Check open enrolments after a merge or retirement

Older releases could retire a pathway and leave its open enrolments
behind. A merge can also leave a person enrolled twice on the survivor.
Run the [AD-49 report](operations/ad-49-open-enrolments.sql) from this
directory with a read-only account on the standalone registry's synthetic
PostgreSQL 19 database. The query reads across pathways outside the API's
permission checks. Restrict access to the database and the resulting IDs.

```sh
PGOPTIONS='-c default_transaction_read_only=on' \
  psql -X "${CARE_PATHWAY_DB_URL:?set the synthetic registry URL}" -v ON_ERROR_STOP=1 \
  -f operations/ad-49-open-enrolments.sql
```

| Finding | What to review |
| --- | --- |
| `pathway_unavailable` | An active or on-hold enrolment points to a missing or retired pathway. Check the pathway history and whether the person is missing from the caseload. |
| `multiple_open` | The listed enrolments share a person and a live pathway. Check whether each is intentional. The order of the IDs carries no priority. |

The check reads current rows. It cannot prove a merge caused a finding
or recover a closed enrolment. An invalid or nil person UUID cannot
establish a repeat. Leave decisions about moving or closing an enrolment
to the responsible team. The check changes nothing.

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
