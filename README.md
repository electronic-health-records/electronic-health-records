# Electronic Health Record

Open-source electronic health record software: a safe, append-only, audited longitudinal patient record,
with FHIR R4 (and read-only R5) views of part of the record, and explainable patient identity matching.

> **Pre-release scaffold. Not for clinical use. Do not enter real patient data.** Not clinically validated.
> What is built is stated feature by feature in each project's specification, the
> [service's](electronic-health-record-service-with-rust/spec/index.md) first, then the [clinician UI's](electronic-health-record-ui-with-svelte/spec/index.md) and the [matcher's](electronic-health-record-matcher-with-rust/spec/index.md). See also
> [the path to production](governance/production-readiness.md) for what production means and what must be done first,
> and [adoption](spec/adoption/index.md) for what a buyer asks and where each answer is.

Project site: <https://electronic-health-records.github.io> (source: [electronic-health-records.github.io](https://github.com/electronic-health-records/electronic-health-records.github.io)).

| Subproject | What it is | Run | Test |
|---|---|---|---|
| [`electronic-health-record-matcher-with-rust`](electronic-health-record-matcher-with-rust) | Rust library: the `Patient` identity type and the explainable matching engine | `cargo run -- a.json b.json` | `cargo test`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check` |
| [`electronic-health-record-service-with-rust`](electronic-health-record-service-with-rust) | Axum and `axa` service; the API identity DTO is the matcher's `Patient` | `cargo run -- start` (needs Postgres) | `cargo test --lib`; `cargo test --test main audit_immutable:: -- --ignored` (needs Postgres) |
| [`modules/revenue-cycle-management-service/revenue-cycle-management`](modules/revenue-cycle-management-service/revenue-cycle-management) | Rust library for billing: charges, claims, payments, receivables; standalone, the service does not use it | a library; see its README | `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` |
| [`modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust`](modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust) | Axum and `axa` service over that library; stateless, no sign-in, does not start in production | `cargo run -- start` | `cargo test` |
| [`modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte`](modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte) | SvelteKit 3 and Lily Design System UI for that service | `pnpm install && pnpm dev` (needs the service) | `pnpm run check`, `pnpm exec vitest run`, `pnpm exec playwright test` |
| [`modules/clinical-decision-support`](modules/clinical-decision-support) | Clinical decision support: the NEWS2 score, rules as data, a CDS Hooks 2.0 service and a UI; standalone, the record does not use it; no clinician has reviewed it | see its README | `EHR_CI_ONLY=cds sh scripts/ci-local.sh --fast` |
| [`modules/intensive-care-unit`](modules/intensive-care-unit) | Intensive care: SOFA, CAM-ICU, the ICU Liberation bundle and the validated-reading rule; a pure Rust library, an Axum service and a SvelteKit UI; adult only; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=icu sh scripts/ci-local.sh --fast` |
| [`modules/laboratory`](modules/laboratory) | Laboratory: a result flag that says when it does not know, and a delta check; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/pharmacy`](modules/pharmacy) | Pharmacy: allergy, interaction and renal checks and a medicines reconciliation, over knowledge the caller supplies; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/emergency-department`](modules/emergency-department) | Emergency department: time-to-treatment clocks and a tracking-board order that never puts an untriaged patient last; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/operating-theatre`](modules/operating-theatre) | Operating theatre: a checklist phase that cannot be ticked by leaving it blank, and count reconciliation; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/maternity-neonatal`](modules/maternity-neonatal) | Maternity and neonatal: a banded early-warning chart, as data, that never reads a missing observation as normal; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/paediatrics`](modules/paediatrics) | Paediatrics: a weight-based dose with a ceiling, a new weight compared with the last one, and the choice of a chart by age that never guesses; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/task-management`](modules/task-management) | Task management and handover: a validated workflow, a due state that says when it does not know, and a handover that is complete only when the named person acknowledged it; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/care-pathway`](modules/care-pathway) | Care pathway: a registry of clinical care pathway identities (not their content) with explainable duplicate matching; a matcher, an Axum and `axa` service, a SvelteKit UI; copied from another repository; no clinician review; standalone, the record does not call it | see its README | `EHR_CI_ONLY=cpw sh scripts/ci-local.sh --fast` |
| [`modules/patient-flow`](modules/patient-flow) | Patient flow: a bed is available only when known to be free, occupancy and shortfall as ranges, and a discharge ready only when every criterion is recorded; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/vaccinations`](modules/vaccinations) | Vaccinations: which doses of a course count and which is next, the questions before a dose, whether a vial may be used, and who had a withdrawn batch; a pure Rust library; the UK's published childhood schedule is built in, unreviewed; the record uses it (RC-5); its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/nutrition`](modules/nutrition) | Nutrition: a screening score that is never made from blanks, weight change, food against a diet order, intake against a target, and whether a feeding tube was checked; a pure Rust library; the published GLIM criteria for malnutrition are built in, unreviewed; the record uses the criteria and the weight rule (EM-3), and none of the rest; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/oncology`](modules/oncology) | Oncology: whether a cycle of treatment may start, and a lifetime dose; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/histology`](modules/histology) | Histology: which specimen a slide came from, and whether a container is the one asked for; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/pathology`](modules/pathology) | Pathology: whether a report is complete, which version counts, and who read an older one; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/gerontology`](modules/gerontology) | Gerontology: a share of deficits with its range, and a change in what somebody can do; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/psychology`](modules/psychology) | Psychology: a questionnaire's score, the answers that need somebody now, and a change between two scores; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/radiology`](modules/radiology) | Radiology: the questions before a scan, the side, and whether an urgent finding reached somebody; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/neurology`](modules/neurology) | Neurology: a time window from when somebody was last well, and an examination with parts nobody could test; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/virology`](modules/virology) | Virology: what a negative test means, and a change in viral load; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/haematology`](modules/haematology) | Haematology: a blood group confirmed by two samples, and the last check of a unit of blood; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/gynaecology`](modules/gynaecology) | Gynaecology: whether somebody may be pregnant, and when screening is next due; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/urology`](modules/urology) | Urology: stents and catheters that must come out, and the other kidney before one is operated on; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/nephrology`](modules/nephrology) | Nephrology: a rise in a kidney marker from somebody's own usual value, and when dialysis was last done in full; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/physiology`](modules/physiology) | Physiology: whether a measurement of the body can be used, and a fall in a value on standing up; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/kinesiology`](modules/kinesiology) | Kinesiology: a joint compared with the other side, and what somebody may not do yet; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/immunology`](modules/immunology) | Immunology: an allergy label that stands until it is removed for a reason, and defences weakened by treatment; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/dermatology`](modules/dermatology) | Dermatology: a mark on the skin compared with last time, and whether this is the place that was biopsied; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/ophthalmology`](modules/ophthalmology) | Ophthalmology: sight compared with last time, and the last check of a lens before it goes into an eye; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/gastroenterology`](modules/gastroenterology) | Gastroenterology: whether "nothing found" came from a whole examination, and whether a feeding tube may be used; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/cardiology`](modules/cardiology) | Cardiology: two blood samples compared for a change, and a medicine that must go on while a stent is new; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/endocrinology`](modules/endocrinology) | Endocrinology: a glucose reading and the check after a low one, and whether somebody may depend on steroid medicine; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/otolaryngology`](modules/otolaryngology) | Otolaryngology: whether somebody breathes only through an opening in the neck, and hearing compared with last time; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/neonatology`](modules/neonatology) | Neonatology: the age of a baby born early, and a limit that depends on the age in hours; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/rheumatology`](modules/rheumatology) | Rheumatology: the time between two doses of a medicine that is not taken daily, and the blood tests before the next supply; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/anaesthetics`](modules/anaesthetics) | Anaesthetics: how long somebody has gone without food and drink, and how much local anaesthetic they have had from everyone; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/obstetrics`](modules/obstetrics) | Obstetrics: the blood that a woman has lost, added up, and how far a pregnancy is from the one agreed due date; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/geriatrics`](modules/geriatrics) | Geriatrics: whether blood pressure falls on standing, and how much the medicines somebody takes add up to; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/physical-therapy`](modules/physical-therapy) | Physical therapy: the warning signs asked about before treatment, and whether there is enough help to move somebody; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/hormone-therapy`](modules/hormone-therapy) | Hormone therapy: whether a hormone that must not be taken alone has its companion, and whether a blood sample was taken at the right time; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/occupational-therapy`](modules/occupational-therapy) | Occupational therapy: whether the equipment that somebody needs at home is there before they go, and whether a splint may stay on; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/speech-therapy`](modules/speech-therapy) | Speech therapy: what a trial of swallowing showed, and whether somebody's yes and no can be relied on; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/respiratory-therapy`](modules/respiratory-therapy) | Respiratory therapy: oxygen saturation against the range prescribed for this person, and whether an oxygen cylinder lasts the journey; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/cognitive-behaviour-therapy`](modules/cognitive-behaviour-therapy) | Cognitive behaviour therapy: whether somebody was asked about harming themselves and what came of it, and sessions missed in a row; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/chemotherapy`](modules/chemotherapy) | Chemotherapy: an ordered dose against the one worked out from weight or body surface, and whether a medicine may be given this way; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/radiotherapy`](modules/radiotherapy) | Radiotherapy: whether the next treatment of a course may be given, and radiation that a part of the body has had before; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/immunotherapy`](modules/immunotherapy) | Immunotherapy: whether a new symptom can come from immunotherapy months ago, and whether somebody may leave after an injection; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/acupuncture`](modules/acupuncture) | Acupuncture: whether every needle that went in came out, and points to leave alone for this person; a pure Rust library; no clinical content built in; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=mods sh scripts/ci-local.sh --fast` |
| [`modules/patient-administration-system`](modules/patient-administration-system) | Patient administration: appointments, waiting lists, reminders, transport; REST, FHIR R5 and HL7 v2; administrative, not clinical; standalone, the record does not call it; its own specification, hazard log and backlog | see its README | `EHR_CI_ONLY=pas sh scripts/ci-local.sh --fast` |
| [`electronic-health-record-ui-with-svelte`](electronic-health-record-ui-with-svelte) | SvelteKit 3, Svelte 5 UI with a backend-for-frontend proxy | `pnpm install && pnpm dev` | `pnpm run check`, `pnpm exec vitest run`, `pnpm exec playwright test` |
| [`electronic-health-record-mobile-app-with-swift`](electronic-health-record-mobile-app-with-swift) | iOS app: Swift 6, SwiftUI, Lily Design System for Swift; a scaffold | `sh scripts/fetch-lily.sh`, then open `App/ElectronicHealthRecord.xcodeproj` | `swift test`; the iOS Simulator build |
| [`electronic-health-record-mobile-app-with-kotlin`](electronic-health-record-mobile-app-with-kotlin) | Android app: Kotlin, Jetpack Compose, Lily Design System for Kotlin; a scaffold | `sh scripts/fetch-lily.sh && ./gradlew :app:installDebug` | `./gradlew :core:test :app:testDebugUnitTest :app:assembleDebug` |

The Rust toolchain is pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (1.101.0). The UI needs Node 26 and
pnpm; its browser tests stub the backend, so they do not need the service.

## Try it

Eight [tutorials](docs/tutorials/index.md), starting with:

1. [Match two records](docs/tutorials/01-match-two-records/index.md): the patient matcher on example files. Needs Git and Rust.
2. [Run the record on your machine](docs/tutorials/02-run-the-record/index.md): the API, sign-in and the clinician
   interface with 24 made-up patients. Needs Podman, Rust, Node 26 and pnpm.

```sh
sh scripts/try-it.sh up      # then open http://127.0.0.1:4310 and sign in as it says
sh scripts/try-it.sh down    # stop it and delete its data
```

Development only, on `127.0.0.1` only, with made-up people.

## Run the API from a fresh clone

`compose.yaml` runs the API with its database (and starts a Redis cache that nothing in the stack reads yet), **for this machine only**: nothing in it is encrypted between the
containers, and it listens on `127.0.0.1` alone. Login is enforced, so the API needs the public keys of
whatever issues your tokens; without them it refuses to start.

```sh
POSTGRES_PASSWORD=change-me EHR_PASETO_KEYS_URL=https://auth.example.com/.well-known/paseto-keys \
  podman compose up -d --build --wait
curl -fsS http://localhost:1241/_health/live
```

A whole deployment on one machine, with TLS 1.3, private networks, a second factor and encrypted copies, and a script that
tries each of those: [`operations/example-deployment`](operations/example-deployment/README.md). Also not for clinical use.

Keycloak (development) and standalone PostgreSQL/Redis under Podman: [`operations/keycloak/README.md`](operations/keycloak/README.md).

## How the parts fit

A solid line is built and tested; a dashed line is planned, with nothing built. The detail, and what "built" does not
cover, is in [`spec/08-architecture.md`](spec/08-architecture.md).

```mermaid
flowchart LR
  clinician(["Clinician or patient"])
  sender(["Hospital system sending HL7 v2"])
  others(["Other systems that subscribe"])
  idp["Identity provider: OpenID Connect, run by the deployer"]

  subgraph clients ["Clients"]
    ui["Clinician UI: SvelteKit with a backend for the frontend"]
    apps["iOS and Android apps: scaffolds"]
  end

  subgraph service ["Service: Axum and axa"]
    api["REST API under /api, version in a header"]
    fhir["FHIR R4 facade, and R5 read-only"]
    mllp["HL7 v2 listener over MLLP"]
    policy["Policy: roles, relationships, consent, emergency access"]
    audit["Audit trail: append-only, hash-chained"]
    outbox["Outbox relay: checks policy again before anything leaves"]
  end

  matcher["Matcher: a pure library that says whether two records are one person"]
  db[("PostgreSQL 19")]
  search["Search index"]
  terms["Terminology service"]

  clinician --> ui
  clinician --> apps
  ui -- signs in --> idp
  ui --> api
  apps -. no HTTP client yet .-> api
  sender --> mllp
  api --> policy
  fhir --> policy
  mllp --> policy
  policy --> audit
  api --> matcher
  api --> db
  fhir --> db
  mllp --> db
  audit --> db
  db -. nothing enqueues yet .-> outbox
  outbox -. subscriptions and webhooks .-> others
  api -.-> search
  api -.-> terms
```

## Where things live

- [`spec/`](spec/index.md): the living specification (start at `spec/index.md`).
- [`plan.md`](plan.md): the research and decisions (standards, products, evidence, architecture, milestones).
- [`tasks.md`](tasks.md): the backlog of record (see [`spec/14-implementation-status.md`](spec/14-implementation-status.md) for current counts).
- [`agents/`](agents/index.md): guidance for AI agents. Each subproject has an `AGENTS.md`.
- [`LICENSES/`](LICENSES): the licence texts, one `<id>/index.md` each.

## About the project

[Contributing](CONTRIBUTING.md) · [Governance](GOVERNANCE.md) · [Maintainers](MAINTAINERS.md) ·
[Security](SECURITY.md) · [Safety concerns](governance/clinical-safety/safety-concerns.md) · [Changelog](CHANGELOG.md) · [News](NEWS.md) · [Request for comments](RFC.md) ·
[AI statement](AI_STATEMENT.md) · [How to cite](CITATION.cff)

## Licence

Any of these, or contact us for custom terms. [`LICENSE.md`](LICENSE.md) explains the choice.

* [MIT](LICENSES/mit/index.md) · [Apache-2.0](LICENSES/apache-2.0/index.md) · [BSD-3-Clause](LICENSES/bsd-3-clause/index.md) ·
  [GPL-2.0-only](LICENSES/gpl-2.0-only/index.md) · [GPL-3.0-only](LICENSES/gpl-3.0-only/index.md) ·
  [OGL-UK-3.0](LICENSES/ogl-uk-3.0/index.md) · [CC-BY-SA-4.0](LICENSES/cc-by-sa-4.0/index.md) ·
  [CECILL-B](LICENSES/cecill-b/index.md)

SPDX expression: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 OR CECILL-B`.
