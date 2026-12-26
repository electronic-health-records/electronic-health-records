# Subprojects

```
UI (SvelteKit)  ──REST/FHIR──►  Service (Axum, axa)  ──crates.io dependency──►  Matcher (pure)
                                ▲    │
iOS app (SwiftUI)  ──REST───────┤    └──► PostgreSQL 19
Android app (Compose) ──REST────┘
```

`modules/revenue-cycle-management-service/revenue-cycle-management` (a pure library, published as `revenue-cycle-management`) stands alone: nothing above
depends on it, and it depends on nothing here. Beside it, `modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte` (SvelteKit) calls
`modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust` (Axum, `axa`), which uses the library. Neither calls the record's service.

`modules/clinical-decision-support` stands alone too: a UI (SvelteKit) calls a CDS Hooks service (Axum, `axa`), which uses a rules
engine, which uses a NEWS2 crate (both pure). The record's service does not call it.

`modules/intensive-care-unit` stands alone too, in three parts: a pure Rust crate (`intensive-care-unit-scores-with-rust`, no IO, only `serde`) with SOFA, CAM-ICU, the ICU Liberation bundle and the rule that a device reading is not a charted value; a stateless Axum and `axa` service over it (`-service-with-rust`, loopback only, no sign-in); and a SvelteKit 3 UI on the Lily Design System (`-ui-with-svelte`). It has its own hazard log and reviewer list, and nothing in it is clinically reviewed.

Ten more modules are each one pure Rust library with its own hazard log, spec and backlog, and **no clinical content built in** (every range, rule and chart is data the caller supplies with its source; vaccinations and nutrition also hold published content in `src/content`, each figure with its document): `modules/laboratory` (`laboratory-results-with-rust`), `modules/pharmacy` (`pharmacy-safety-with-rust`), `modules/emergency-department` (`emergency-flow-with-rust`), `modules/operating-theatre` (`theatre-safety-with-rust`), `modules/maternity-neonatal` (`maternity-observations-with-rust`), `modules/paediatrics` (`paediatrics-safety-with-rust`), `modules/task-management` (`ward-tasks-with-rust`), `modules/patient-flow` (`patient-flow-with-rust`), `modules/vaccinations` (`vaccination-safety-with-rust`) and `modules/nutrition` (`nutrition-safety-with-rust`). Their gates are `mods-*`, one set for these ten and the eleven below. The record's service uses the vaccinations and nutrition ones as libraries (RC-5, EM-3), so a change to their code runs the service's jobs too. None has a service or a UI of its own yet (each module's `tasks.md` lists them).

Eleven specialty modules stand on the same terms, in the same `mods-*` gates, and the record uses none of them: `modules/oncology` (`oncology-safety-with-rust`), `modules/histology` (`histology-tracking-with-rust`), `modules/pathology` (`pathology-reports-with-rust`), `modules/gerontology` (`gerontology-assessment-with-rust`), `modules/psychology` (`psychology-measures-with-rust`), `modules/radiology` (`radiology-safety-with-rust`), `modules/neurology` (`neurology-safety-with-rust`), `modules/virology` (`virology-results-with-rust`), `modules/haematology` (`haematology-safety-with-rust`), `modules/gynaecology` (`gynaecology-safety-with-rust`), `modules/urology` (`urology-safety-with-rust`).

Four more joined them on 2026-12-25, on the same terms: `modules/nephrology` (`nephrology-safety-with-rust`), `modules/physiology` (`physiology-measures-with-rust`), `modules/kinesiology` (`kinesiology-measures-with-rust`), `modules/immunology` (`immunology-safety-with-rust`).

Eight more came later that day, on the same terms: `modules/dermatology` (`dermatology-safety-with-rust`), `modules/ophthalmology` (`ophthalmology-safety-with-rust`), `modules/gastroenterology` (`gastroenterology-safety-with-rust`), `modules/cardiology` (`cardiology-safety-with-rust`), `modules/endocrinology` (`endocrinology-safety-with-rust`), `modules/otolaryngology` (`otolaryngology-safety-with-rust`), `modules/neonatology` (`neonatology-safety-with-rust`), `modules/rheumatology` (`rheumatology-safety-with-rust`).

Three more followed, on the same terms: `modules/anaesthetics` (`anaesthetics-safety-with-rust`), `modules/obstetrics` (`obstetrics-safety-with-rust`), `modules/geriatrics` (`geriatrics-safety-with-rust`).

Ten more followed on 2026-12-26, for treatments and not for specialties, on the same terms: `modules/physical-therapy` (`physical-therapy-safety-with-rust`), `modules/hormone-therapy` (`hormone-therapy-safety-with-rust`), `modules/occupational-therapy` (`occupational-therapy-safety-with-rust`), `modules/speech-therapy` (`speech-therapy-safety-with-rust`), `modules/respiratory-therapy` (`respiratory-therapy-safety-with-rust`), `modules/cognitive-behaviour-therapy` (`cognitive-behaviour-therapy-safety-with-rust`), `modules/chemotherapy` (`chemotherapy-safety-with-rust`), `modules/radiotherapy` (`radiotherapy-safety-with-rust`), `modules/immunotherapy` (`immunotherapy-safety-with-rust`), `modules/acupuncture` (`acupuncture-safety-with-rust`).

`modules/care-pathway` is a registry of clinical care pathway identities with explainable duplicate matching, in six parts: `care-pathway-matcher-with-rust`, `care-pathway-service-with-rust` (Axum and `axa`, PostgreSQL), `care-pathway-ui-with-svelte`, and three vendored libraries (`entity-ref-with-rust`, `integrity-mac-with-rust`, `authentication-verifier-with-rust`). It was copied from another repository on 2026-12-21 and stands alone; its gates are `cpw-*`. Its database suites, browser tests and container build have not been run here.

`modules/patient-administration-system` stands alone as well, and keeps its own Cargo workspace: an Axum and `axa` service (with a domain crate, an HL7 v2 codec crate and a migrations crate), a server-rendered dashboard, a SvelteKit UI and two patient apps. It reaches identity and workforce services of its own over HTTP, and it does not call the record's service (the boundary is OQ-PA1).

The dependency direction is strictly downward. The matcher depends on nothing in the workspace. The service uses the
matcher's `Patient` and `MatchResult` directly as API bodies. The UI reaches the service only through its own
`/api/proxy` route. The two mobile apps are OAuth public clients that call the service's `/api` directly, with no
BFF; each keeps its rules in a core with no UI, and both build against a pinned Lily Design System checkout
(`scripts/fetch-lily.sh`). See [`spec/mobile-apps`](../spec/mobile-apps/index.md) and the entity spec §8.
