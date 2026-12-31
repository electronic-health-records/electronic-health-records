# AGENTS.md — Electronic Health Record

Entry point for AI coding agents at the repository root. Twenty-two projects live here, the clinical decision support one in four parts, the intensive care unit one in three, the patient administration one in five and the care pathway one in six, and forty-six small modules of pure rules; each has its own `AGENTS.md`.

| Project | Directory | Guide |
| --- | --- | --- |
| Service (Axum and `axa`, REST + FHIR API, PostgreSQL) | `electronic-health-record-service-with-rust` | [AGENTS.md](electronic-health-record-service-with-rust/AGENTS.md) |
| Matcher (pure Rust library, patient identity) | `electronic-health-record-matcher-with-rust` | [AGENTS.md](electronic-health-record-matcher-with-rust/AGENTS.md) |
| Revenue cycle management (pure Rust library, billing; standalone, the service does not use it) | `modules/revenue-cycle-management-service/revenue-cycle-management` | [AGENTS.md](modules/revenue-cycle-management-service/revenue-cycle-management/AGENTS.md) |
| Revenue cycle management service (Axum and `axa`, stateless, no sign-in; separate from the record's service) | `modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust` | [AGENTS.md](modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/AGENTS.md) |
| Revenue cycle management UI (SvelteKit 3, Lily Design System) | `modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte` | [AGENTS.md](modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/AGENTS.md) |
| Clinical decision support (NEWS2 and rules engine libraries, a CDS Hooks service with no sign-in, a UI; standalone, the record does not use it) | `modules/clinical-decision-support` | [AGENTS.md](modules/clinical-decision-support/AGENTS.md) |
| Patient administration (appointments, waiting lists, reminders; Axum and `axa` service, HL7 v2 codec, a server-rendered dashboard, SvelteKit UI, iOS and Android patient apps; administrative, not clinical; standalone, the record does not call it) | `modules/patient-administration-system` | [AGENTS.md](modules/patient-administration-system/AGENTS.md) |
| Intensive care unit (in three parts: a pure Rust scores library for SOFA, CAM-ICU, the ICU Liberation bundle and the validated-reading rule; an Axum and `axa` service; a SvelteKit 3 UI; adult only; standalone, the record does not use it) | `modules/intensive-care-unit` | [AGENTS.md](modules/intensive-care-unit/AGENTS.md) |
| Care pathway (a registry of clinical pathway identities, not their content, with explainable duplicate matching: a matcher library, an Axum and `axa` service with PostgreSQL, a SvelteKit UI and three vendored libraries; copied from another repository; unreviewed; standalone, the record does not use it) | `modules/care-pathway` | [AGENTS.md](modules/care-pathway/AGENTS.md) |
| Forty-six small modules of pure Rust rules, each a library with its own hazard log and no clinical content built in, but for published content in the vaccinations and nutrition ones (laboratory, pharmacy, emergency department, operating theatre, maternity and neonatal, paediatrics, task management and handover, patient flow, vaccinations, nutrition, oncology, histology, pathology, gerontology, psychology, radiology, neurology, virology, haematology, gynaecology, urology, nephrology, physiology, kinesiology, immunology, dermatology, ophthalmology, gastroenterology, cardiology, endocrinology, otolaryngology, neonatology, rheumatology, anaesthetics, obstetrics, geriatrics, physical therapy, hormone therapy, occupational therapy, speech therapy, respiratory therapy, cognitive behaviour therapy, chemotherapy, radiotherapy, immunotherapy, acupuncture; the record uses vaccinations and nutrition, as libraries, and none of the others) | `modules/laboratory`, `modules/pharmacy`, `modules/emergency-department`, `modules/operating-theatre`, `modules/maternity-neonatal`, `modules/paediatrics`, `modules/task-management`, `modules/patient-flow`, `modules/vaccinations`, `modules/nutrition`, `modules/oncology`, `modules/histology`, `modules/pathology`, `modules/gerontology`, `modules/psychology`, `modules/radiology`, `modules/neurology`, `modules/virology`, `modules/haematology`, `modules/gynaecology`, `modules/urology`, `modules/nephrology`, `modules/physiology`, `modules/kinesiology`, `modules/immunology`, `modules/dermatology`, `modules/ophthalmology`, `modules/gastroenterology`, `modules/cardiology`, `modules/endocrinology`, `modules/otolaryngology`, `modules/neonatology`, `modules/rheumatology`, `modules/anaesthetics`, `modules/obstetrics`, `modules/geriatrics`, `modules/physical-therapy`, `modules/hormone-therapy`, `modules/occupational-therapy`, `modules/speech-therapy`, `modules/respiratory-therapy`, `modules/cognitive-behaviour-therapy`, `modules/chemotherapy`, `modules/radiotherapy`, `modules/immunotherapy`, `modules/acupuncture` | [AGENTS.md](modules/laboratory/AGENTS.md), [pharmacy](modules/pharmacy/AGENTS.md), [emergency department](modules/emergency-department/AGENTS.md), [operating theatre](modules/operating-theatre/AGENTS.md), [maternity and neonatal](modules/maternity-neonatal/AGENTS.md), [paediatrics](modules/paediatrics/AGENTS.md), [task management](modules/task-management/AGENTS.md), [patient flow](modules/patient-flow/AGENTS.md), [vaccinations](modules/vaccinations/AGENTS.md), [nutrition](modules/nutrition/AGENTS.md), [oncology](modules/oncology/AGENTS.md), [histology](modules/histology/AGENTS.md), [pathology](modules/pathology/AGENTS.md), [gerontology](modules/gerontology/AGENTS.md), [psychology](modules/psychology/AGENTS.md), [radiology](modules/radiology/AGENTS.md), [neurology](modules/neurology/AGENTS.md), [virology](modules/virology/AGENTS.md), [haematology](modules/haematology/AGENTS.md), [gynaecology](modules/gynaecology/AGENTS.md), [urology](modules/urology/AGENTS.md), [nephrology](modules/nephrology/AGENTS.md), [physiology](modules/physiology/AGENTS.md), [kinesiology](modules/kinesiology/AGENTS.md), [immunology](modules/immunology/AGENTS.md), [dermatology](modules/dermatology/AGENTS.md), [ophthalmology](modules/ophthalmology/AGENTS.md), [gastroenterology](modules/gastroenterology/AGENTS.md), [cardiology](modules/cardiology/AGENTS.md), [endocrinology](modules/endocrinology/AGENTS.md), [otolaryngology](modules/otolaryngology/AGENTS.md), [neonatology](modules/neonatology/AGENTS.md), [rheumatology](modules/rheumatology/AGENTS.md), [anaesthetics](modules/anaesthetics/AGENTS.md), [obstetrics](modules/obstetrics/AGENTS.md), [geriatrics](modules/geriatrics/AGENTS.md), [physical therapy](modules/physical-therapy/AGENTS.md), [hormone therapy](modules/hormone-therapy/AGENTS.md), [occupational therapy](modules/occupational-therapy/AGENTS.md), [speech therapy](modules/speech-therapy/AGENTS.md), [respiratory therapy](modules/respiratory-therapy/AGENTS.md), [cognitive behaviour therapy](modules/cognitive-behaviour-therapy/AGENTS.md), [chemotherapy](modules/chemotherapy/AGENTS.md), [radiotherapy](modules/radiotherapy/AGENTS.md), [immunotherapy](modules/immunotherapy/AGENTS.md), [acupuncture](modules/acupuncture/AGENTS.md) |
| Clinician UI (SvelteKit, Svelte 5, backend-for-frontend) | `electronic-health-record-ui-with-svelte` | [AGENTS.md](electronic-health-record-ui-with-svelte/AGENTS.md) |
| iOS app (Swift, SwiftUI, Lily Design System for Swift; a scaffold) | `electronic-health-record-mobile-app-with-swift` | [AGENTS.md](electronic-health-record-mobile-app-with-swift/AGENTS.md) |
| Android app (Kotlin, Jetpack Compose, Lily Design System for Kotlin; a scaffold) | `electronic-health-record-mobile-app-with-kotlin` | [AGENTS.md](electronic-health-record-mobile-app-with-kotlin/AGENTS.md) |

Service 0.6.0, domain 0.6.1, matcher 0.15.0, care-pathway-matcher 0.2.0, revenue-cycle-management 0.2.0, vaccination-safety 0.1.1, nutrition-safety 0.1.1 (crates.io). The record's service, domain and matcher versions there are still the previous ones (HO-17). Rust 1.101.0 (pinned in `rust-toolchain.toml`; minimum supported 1.99 for the services, which axa 0.32 needs, and 1.99 for the matcher), Node 26, pnpm, Podman.
**NOT FOR CLINICAL USE.** This is a scaffold (milestone M0), not clinically validated — do not enter real patient data; see each project's `spec/index.md` (the [service's](electronic-health-record-service-with-rust/spec/index.md) first) for what is and is not built.

## How work is done here

1. **Spec first.** `spec/` and each project's `spec/index.md` are the source of truth. A behavioural change is one
   commit with a spec edit, a code edit and a test edit ([`agents/spec-driven-development.md`](agents/spec-driven-development.md)).
2. **One item, one commit, one push**, then look at CI. Stage named files, never `git add -A`. **Push at will:** the maintainer has authorised agents to push `main` to the mirrors (GitHub, GitLab, Codefloe) after the gates pass, without asking each time. This covers pushes only: never force-push, never skip hooks with `--no-verify`, and still ask before anything else outward-facing (publishing a crate, opening or merging a pull request, deleting a branch).
3. **Say plainly what is not built or not tested.** Every change to `CHANGELOG.md` states what was not done or not
   verified. Never weaken a guard or a census test to get green; fix the cause or record why.
4. **Clinical risk.** If a change could alter what a clinician sees, decides or signs, say so and update `governance/clinical-safety/hazard-log.csv` (task AS-1) in the same commit; a `clinical-impact` PR without that change fails CI. Never set a hazard to `accepted` or `closed`: only the Clinical Safety Officer does. When unsure, treat it as clinical.
5. **Run the gates before pushing** (below), and `sh scripts/generate-status.sh` after adding tests or ticking tasks, and
   `python3 scripts/generate-llms.py` after adding or moving a document it lists (`llms.txt`, `llms.json`), or the docs job fails; `python3 scripts/generate-schema-map.py` after a migration adds a table or view (`spec/schema-map.md`); `python3 scripts/generate-requirements-trace.py` after changing a functional requirement or `governance/requirements-trace.csv`; `python3 scripts/generate-measures.py` after adding a hazard or changing `governance/clinical-safety/measures.csv`.

## Gates

`sh scripts/ci-local.sh --changed` runs `--smoke` (fmt, checked-arithmetic, lint, single-pass clippy/check, unit/smoke tests, fail-fast) on only the changed projects and defers integration, DB, browser and container suites to `--fast`, `--full` or free GitHub Actions CI ([`spec/local-ci.md`](spec/local-ci.md)). By hand:

```bash
# matcher and service
cargo fmt --all --check && cargo clippy --workspace --all-targets --all-features -- -D warnings && cargo test --workspace
# and the documentation, private items included (a broken link or a missing public doc fails)
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items --workspace
# service database tests need Postgres 19 (ports 5432/6379 are often taken: override them)
#   TEST_DB_PORT=5543 TEST_REDIS_PORT=6390 podman compose -f electronic-health-record-service-with-rust/compose.test.yaml up -d --wait
#   DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test cargo test --test main audit_immutable:: -- --ignored --test-threads=1
# UI (another project may hold port 4173: use PW_PORT; the port after it is used too, for the theme cookie tests)
cd electronic-health-record-ui-with-svelte && pnpm run lint && pnpm run check && pnpm run check:tests && pnpm exec vitest run && PW_PORT=4183 CI=true pnpm exec playwright test
# mobile apps (spec/mobile-apps): each app's tests and build; each script fetches the pinned Lily checkout (Xcode for iOS; a JDK and the Android SDK for Android)
sh scripts/gates/mobile-swift-test.sh && sh scripts/gates/mobile-swift-build.sh && sh scripts/gates/mobile-kotlin-test.sh && sh scripts/gates/mobile-kotlin-build.sh
# load and benchmarks (spec/performance-testing.md): a release build on a scratch database; `--profile standard` to measure
sh scripts/load/run-local.sh --profile smoke && (cd electronic-health-record-matcher-with-rust && cargo bench --bench matcher -- --test)
# docs
python3 scripts/check-links.py . && sh scripts/generate-status.sh --check && python3 scripts/generate-llms.py --check && python3 scripts/generate-schema-map.py --check
```

## Things that are easy to get wrong

- API versioning is the `Accepts-version` request header on the unversioned `/api` path. Never add `/api/v1`, `/api/v2` or any
  version segment to a route ([`spec/09-api-surface.md`](spec/09-api-surface.md)).
- The crate and binary are `electronic-health-record`; migrations are `.sql` files in the service's `migrations/`, with no down files;
  the directories keep their `-with-rust` / `-with-svelte` names. Run `electronic-health-record check` to validate `axa`'s settings with no database; the service's own `EHR_*` settings are checked at boot. The service's `src/bin/main.rs` needs the explicit
  `[[bin]]` entry in `Cargo.toml`.
- `localhost` can resolve to IPv6 `::1` where another project is listening. When curling a local service, use
  `127.0.0.1`.
- The matcher's `Patient` is the API identity DTO. Do not add an adapter type; change the matcher and its spec.
- The clinical record is append-only. There is no delete path for clinical data and no migration may add one;
  `audit_events` is protected by database triggers.
- Absent evidence is `null` with a reason, never zero. A missing field blocks an automatic patient link; it never
  counts as agreement.
- SvelteKit 3: environment variables are declared in `src/env.ts` with `defineEnvVars` and read from
  `$app/env/private`, not `$env/dynamic/private`. Computed styles use Svelte's `style:` directive; the CSP forbids
  inline `style=""`.
- `axum-test` follows `axa`: a second copy gives errors that say `TestServer` does not match `TestServer`.
- Run `sh scripts/install-hooks.sh` once per clone: it makes git run `.githooks/pre-commit` (UI lint, `cargo fmt --check`, generated docs, links; only what the staged files need) and `.githooks/pre-push` (`ci-local.sh --smoke` by default via `EHR_PRE_PUSH_MODE`, deduplicated across mirror pushes). Skip either once with `--no-verify`; CI runs everything either way.
- Use Podman (`podman build`, `podman compose`), not Docker, everywhere: instructions, scripts and CI. Container files are named `Containerfile` and `.containerignore`. The one exception is `.dockerignore`, a symlink to `.containerignore`: `podman compose` may hand off to `docker-compose`, which reads only `.dockerignore`, and without it sends `target/` (hundreds of GB) as build context. Edit `.containerignore`; never replace the symlink with a copy.
- The Podman VM's clock drifts (after sleep, say). Keycloak then issues tokens that are already expired by the host's clock, and the API answers
  401 `keycloak: … InvalidSignature` (the verifier keeps only the last key's error, so expiry looks like a bad signature). Compare `date -u +%s`
  with `podman exec <container> date -u +%s`; reset with `podman machine ssh "sudo date -u -s @$(date -u +%s)"`.
- The API image needs a Podman VM with about 16 GB or more: `fhir-r4` and `fhir-r5` each take about 4.5 GB to compile at `opt-level=3`, side by side. With 12 GB the kernel kills `rustc` (`signal: 9, SIGKILL`; `podman machine ssh 'sudo dmesg'` shows `Out of memory`). Raise it with `podman machine stop && podman machine set --memory 32768 && podman machine start`; that stops every running container.
- Translations are machine-written until a speaker reviews them. Never claim a translation is reviewed.
- **GPL licence boundary (ER-1):** this repository is offered under a choice of licences. Ideas and findings from a GPL project may be read and written up; its code, schema, recordings and test data are never copied here.
