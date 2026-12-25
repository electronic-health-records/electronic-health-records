# Test and Local CI Optimization Specification (TO)

**Status:** active specification covering `LC-20` through `LC-27` (2026-12-18). This document specifies the normative rules, invariants, cache boundaries, change-classification contracts, execution tiers, and verification harnesses that keep local testing fast and CPU-frugal without weakening safety, clinical, security, or release guarantees.

The key words `MUST`, `MUST NOT`, `REQUIRED`, `SHALL`, `SHALL NOT`, `SHOULD`, `SHOULD NOT`, `RECOMMENDED`, `MAY`, and `OPTIONAL` in this document are to be interpreted as described in RFC 2119 and RFC 8174.

Related specifications: [Specification index](../../index.md), [Testing strategy](../../11-testing-strategy.md), [Local CI/CD](../../local-ci.md), [Performance testing](../../performance-testing.md), and [Rust checked arithmetic](../../rust-checked-arithmetic/index.md).

---

## 1. Problem & Non-Weakening Safety Invariants

Interactive edits, hook runs, and multi-agent verification previously saturated local CPU and wall clock because: (1) consecutive `cargo clippy` gates invalidated each other's fingerprint cache via CLI flag differences; (2) compiler wrapper overrides changed `CC`/`CXX`, forcing native dependency rebuilds; (3) pure-CPU tests allocated inside 8-million-cell loops, built unoptimized dependencies, checked symmetric grids twice, or booted 68 separate `jsdom` browser environments for pure TypeScript unit suites; (4) `git push` across `origin`'s four mirror `pushurl` destinations ran full `--fast` gates four times back-to-back; and (5) GitHub Actions ran database, FHIR, and 15-minute container builds on matcher-only and UI-source changes.

Optimizations in this repository are governed by four strict non-weakening invariants:

- **TO-SAFE-1 (No assertion or threshold weakening).** An optimization MUST NOT delete tests, relax assertions, skip failing tests to force green, lower coverage floors, weaken Clippy `deny` rules, or silence a census test. Pairwise or algebraic reductions MUST preserve exact coverage of the underlying state space (see `TO-CPU-3`).
- **TO-SAFE-2 (Arithmetic overflow checking stays enabled).** Every `[profile.test]` and `[profile.release]` configuration MUST keep `overflow-checks = true` (`RCA-ENF-4`). Increasing optimization levels (`opt-level = 1` or `2`) MUST NOT disable runtime overflow or debug assertions in tests.
- **TO-SAFE-3 (No silent skips).** Any check omitted by `--smoke` or `--changed` MUST be named in the terminal summary as deferred, and any gate narrowed by `EHR_CI_ONLY` MUST be recorded as `off`. A gate that cannot run due to missing local prerequisites MUST emit `SKIP` with its reason and exit non-zero (`exit 2`) unless `EHR_CI_ALLOW_SKIP=1` is explicitly set.
- **TO-SAFE-4 (Deferred checks run upstream before merge/release).** Every gate deferred from `--smoke` or `--changed` (integration binaries `tests/main.rs`, exhaustive matcher grids, `rustdoc`, cross-project censuses on unchanged crates, database suites, Playwright browser suites, FHIR validator, Podman containers, `cargo deny`, MSRV, CodeQL, and `gitleaks`) MUST remain enforced by `--fast`, `--full`, or [`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml) (`ci-ok`).

---

## 2. Execution Tiers & Gate Ordering

Local and hosted verification operate across five explicit tiers so routine feedback takes seconds while clean-room verification remains complete:

| Tier | Entry point | Scope | Default stop behaviour | When run |
|---|---|---|---|---|
| 0 (`pre-commit`) | [`.githooks/pre-commit`](../../../.githooks/pre-commit) | UI lint, `cargo fmt --check`, generated docs, relative links, private-identifier scan on staged files | Stop on error | Every `git commit` |
| 0b (`pre-push`) | [`.githooks/pre-push`](../../../.githooks/pre-push) | `--smoke` (`EHR_PRE_PUSH_MODE=smoke\|fast\|full\|off`) for pushed changed projects + `docs`, deduplicated across 4 mirrors | Fail-fast in `--smoke` | Every `git push` |
| 1a (`--changed`) | [`scripts/ci-local.sh`](../../../scripts/ci-local.sh) `--changed [base]` | Dirty tree (else `HEAD~1..HEAD`, else `<base>..HEAD` + worktree); selects touched local projects via [`scripts/ci-changes.sh`](../../../scripts/ci-changes.sh); defaults to `--smoke` | Fail-fast (`--keep-going` overrides) | After each focused edit |
| 1b (`--smoke`) | `sh scripts/ci-local.sh --smoke` | Cheap-first 3-stage pipeline across selected projects (no integration binaries, exhaustive grids, `rustdoc`, DB, Playwright, or container drills) | Fail-fast (`--keep-going` overrides) | Quick cross-repo confidence |
| 1c (`--fast`) | `sh scripts/ci-local.sh --fast` | All 33 non-DB/non-container gates (`clippy` `--all-targets`, full `tests/main.rs`, `rustdoc`, UI `check:tests`, mobile tests, Podman alert-rules test, script drills) | Keep-going (`--fail-fast` overrides) | Pre-merge local verification |
| 1d (`--full`) | `sh scripts/ci-local.sh --full` | Adds preflight checks, scratch Postgres migrations + DB tests, `scratch-db-test`, PQ-TLS DB, load smoke, Criterion smoke, `try-it` + tutorial checks, MSRV, mobile builds, Playwright, LLVM coverage, FHIR validator, Podman containers, and signed gate record | Keep-going (`--fail-fast` overrides) | Before releases / major milestones |
| 2 / 3 (CI) | [`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml) | Clean `x86-64` Linux (+ macOS Swift) run gated by `changes` on pushes/PRs, plus unconditional nightly schedule and [`release.yml`](../../../.github/workflows/release.yml) | Independent per job (`ci-ok` fails on failure, cancellation, abandonment, or disallowed skip) | Every push, PR, and nightly `03:17 UTC` |

- **TO-TIER-1 (Cheap-first ordering in `--smoke`).** [`scripts/ci-local.sh`](../../../scripts/ci-local.sh) `--smoke` MUST execute in three stages:
  1. Zero-build checks (`matcher-fmt`, `service-fmt`, `service-checked-arithmetic`, `ui-lint`, and fast repository document/link/status/llms/schema/hazard/private-identifier/locale-sitemap/gate checks, plus script-test harnesses when `EHR_SMOKE_SCRIPT_TESTS=1` or scripts/workflows changed);
  2. Single-pass static compilation and type checks (`matcher-clippy-arithmetic`, `service-clippy-arithmetic`, `ui-check`);
  3. Fast unit/smoke suites (`matcher-test-smoke`, `service-test-smoke`, `ui-unit`, plus `mobile-swift-test` and `mobile-kotlin-test` when their platforms are available).
- **TO-TIER-2 (Fail-fast default in `--smoke`).** `--smoke` MUST stop after the first failing gate unless `--keep-going` is supplied, while `--fast` and `--full` MUST continue across all selected gates unless `--fail-fast` is supplied, so full runs diagnose all errors in one pass while smoke runs abort quickly before expensive compilation.
- **TO-TIER-3 (No-op exit on empty change set).** `sh scripts/ci-local.sh --changed` MUST exit `0` without compiling or running any test tool when no files changed in scope (clean tree with no `HEAD~1`, empty range diff, or `ci-changes.sh --local-projects` producing an empty set).
- **TO-TIER-4 (`--changed` diff base selection).** Without `[base]`, `--changed` MUST inspect uncommitted working-tree changes (`git diff --name-only HEAD`, `git diff --cached --name-only`, and untracked non-ignored files) when non-empty, and otherwise inspect `HEAD~1..HEAD`. With `[base]`, it MUST inspect `<base>..HEAD` plus working-tree changes; `--changed upstream` MUST resolve `@{upstream}` with fallback to `git merge-base HEAD origin/main`.

---

## 3. Path Classification & Cross-Project Census Integrity

All automated selection of CI jobs (`rust`, `service`, `ui`, `swift`, `kotlin`) and local project slices (`matcher`, `rcm`, `service`, `ui`, `swift`, `kotlin`, `docs`, plus `--needs-script-docs`) MUST have a single source of truth in [`scripts/ci-changes.sh`](../../../scripts/ci-changes.sh).

- **TO-CHG-1 (Conservative catch-all).** Any changed path not explicitly matched by a rule in `scripts/ci-changes.sh` MUST enable every CI job and every local project (`matcher rcm service ui swift kotlin docs`) and set `--needs-script-docs` to `true`, so new build files or workflows cannot silently bypass checks.
- **TO-CHG-2 (Documentation & generator precedence).** Known docs-only and generator inputs (`electronic-health-record-*/CHANGELOG.md`, `scripts/generate-*.sh`, `scripts/generate-*.py`, `scripts/gates/docs-*`, `docs/*`, `spec/*`, `agents/*`, `locales/*`, `governance/*`, `*.md`, `llms.txt`, `llms.json`, `CITATION.cff`, `CODEOWNERS`) MUST appear above project catch-alls or set only `docs` unless a test or build reads them.
- **TO-CHG-3 (Matcher isolation in CI).** Changes inside `electronic-health-record-matcher-with-rust/*` MUST set `rust=true` and `service=false` in CI mode (and `matcher` in `--local-projects` mode), because the service's database tests, FHIR validator, and container image build against the published crates.io matcher in `Cargo.lock` while `api` still runs the cross-project census tests (`risk_field_census`, `grief_census`, `crate_pages`, `doc_census`, `advisory_expiry`, `licence_files`).
- **TO-CHG-4 (Local vs CI asymmetry for UI source).** Edits under `electronic-health-record-ui-with-svelte/src/*` MUST enable both `ui=true` and `rust=true` (`service=false`) in GitHub Actions so `risk_field_census` and `grief_census` execute on CI without requiring Postgres/FHIR/container builds, whereas `--local-projects` MUST emit `ui` alone so local Svelte edits never trigger Rust recompilation.
- **TO-CHG-5 (External-file-read census enforcement).** [`scripts/test_ci_changes.sh`](../../../scripts/test_ci_changes.sh) MUST statically scan source and test files across service, matcher, UI, Swift, and Kotlin crates for cross-directory path references (`../...`, `join("dir/...")`, and repository-root paths) and MUST fail if any referenced file fails to trigger the reading project in CI mode (and `service=true` when the reading Rust integration test carries `#[ignore`).
- **TO-CHG-6 (`script_docs` gating in `--smoke`).** Heavy harness and Podman/Postgres drill tests (`docs-hooks`, `docs-preflight`, `docs-ci-changes`, `docs-release`, `docs-gate-record`, `docs-load-harness`) MUST run in `--smoke` only when `--needs-script-docs` returns `true` (e.g., edits to `scripts/*`, `.githooks/*`, `.github/*`, `docs/tutorials/*`, `operations/monitoring/*`, or unknown paths) or `EHR_SMOKE_SCRIPT_TESTS=1`.

---

## 4. Rust, Cargo & Clippy Build-Cache and Profile Rules

- **TO-RUST-1 (Crate-root lint placement for Clippy fingerprint sharing).** Production-only lints that tests are exempt from under `RCA-SCOPE-4` (the 16 `RCA-ENF-1` arithmetic, cast, lossy-float, string-slice, and `allow_attributes` lints) MUST be declared in crate roots via `#![cfg_attr(not(test), deny(...))]` in library crates ([`electronic-health-record-service-with-rust/src/lib.rs`](../../../electronic-health-record-service-with-rust/src/lib.rs), [`electronic-health-record-service-with-rust/electronic-health-record-domain/src/lib.rs`](../../../electronic-health-record-service-with-rust/electronic-health-record-domain/src/lib.rs), [`electronic-health-record-matcher-with-rust/src/lib.rs`](../../../electronic-health-record-matcher-with-rust/src/lib.rs)) and `#![deny(...)]` in binary entrypoints ([`src/bin/main.rs`](../../../electronic-health-record-service-with-rust/src/bin/main.rs), matcher [`src/main.rs`](../../../electronic-health-record-matcher-with-rust/src/main.rs)). Clippy gate scripts ([`matcher-clippy-arithmetic.sh`](../../../scripts/gates/matcher-clippy-arithmetic.sh), [`service-clippy-arithmetic.sh`](../../../scripts/gates/service-clippy-arithmetic.sh)) MUST invoke `cargo clippy ... -- -D warnings` with NO extra `-D clippy::...` CLI flags so Cargo's fingerprint cache stays shared with `*-clippy.sh`.
- **TO-RUST-2 (`kache` stripping without invalidating `cc-rs`).** Local runner scripts MUST strip `kache/shims` from `PATH` and unset `RUSTC_WRAPPER`, `CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER`, and `CC_KNOWN_WRAPPER_CUSTOM` by default (unless `EHR_CI_KEEP_CACHE=1`). Scripts MUST unset `CC`, `CXX`, `HOST_CC`, and `HOST_CXX` **only** when their existing values contain `kache`, and MUST NOT export a default `CC=/usr/bin/cc` or `CXX=/usr/bin/c++`, preventing `cc-rs` (`rerun-if-env-changed=CC`) from rebuilding native dependencies (`aws-lc-sys`, `ring`, `alloca`) and 27+ downstream crates when alternating between shell `cargo` and `ci-local.sh`.
- **TO-RUST-3 (Smoke library targets only).** `service-test-smoke` MUST run `--workspace --lib --locked` (via `cargo nextest` when installed, else `cargo test`), intentionally omitting `tests/main.rs` integration binaries and `rustdoc` (`cargo doc`) so controller edits do not pay multi-megabyte debug relink costs during rapid local loops. `matcher-test-smoke` MUST run `--workspace --locked` excluding the 7 slow exhaustive grid/property tests (`compare_is_symmetric_over_a_grid`, `no_pair_without_a_shared_verified_identifier_is_linked_automatically`, `properties::compare_*`, `properties::comparing_*`, `properties::removing_*`), which run in `--fast` and CI.
- **TO-RUST-4 (Domain crate boundary preservation).** Pure domain rules live in `electronic-health-record-domain` with zero Axum/`sqlx`/Tokio dependencies ([spec/08-architecture.md](../../08-architecture.md)), allowing unit and policy tests on domain types to compile and re-run without relinking the HTTP server.
- **TO-RUST-5 (Folded integration test binary).** Service and matcher workspaces MUST fold integration modules under a single `tests/main.rs` (`autotests = false`), except where external tooling requires a dedicated process (e.g., `fhir_validator`), eliminating repeated link steps.
- **TO-RUST-6 (Selective test and dependency optimization).** Pure-CPU compute crates (e.g., [`electronic-health-record-matcher-with-rust/Cargo.toml`](../../../electronic-health-record-matcher-with-rust/Cargo.toml)) SHOULD set `[profile.dev.package."*"] opt-level = 2` and `[profile.test] opt-level = 1` with `overflow-checks = true` to accelerate matching/Unicode workloads by an order of magnitude, while maintaining `debug = "line-tables-only"`, `split-debuginfo = "unpacked"`, and `[profile.mutants] debug = "none", incremental = false`. Huge web workspaces (450+ crates including `fhir-r4`/`fhir-r5`) SHOULD NOT enable `opt-level = 1` globally on `[profile.test]` where clean build CPU cost outweighs execution speed-up.
- **TO-RUST-7 (Worktree `CARGO_TARGET_DIR` isolation).** When verification runs inside a temporary `git worktree`, callers SHOULD set a worktree-local `CARGO_TARGET_DIR` so concurrent builds never stall on `.cargo-lock`.

---

## 5. Pure-CPU Unit, Matrix & Property Test Rules

- **TO-CPU-1 (Loop-invariant allocation hoisting).** Exhaustive combinatorial or policy matrix tests (such as `policy::tests::invariants_hold_across_the_whole_matrix` in [`policy.rs`](../../../electronic-health-record-service-with-rust/electronic-health-record-domain/src/policy.rs), exercising 8,093,952 cells) MUST hoist unchanging structs (`Request`, reusable mutable `BreakGlass`), borrow obligations (`Obligation::Mask`) without cloning `BTreeSet`s on the hot path, and construct failure diagnostic strings lazily only inside failing branches.
- **TO-CPU-2 (Pinned invariant counts).** Matrix sweeps that count allowed/denied states MUST assert exact expected totals (`assert_eq!(allows, 150_864)`) so structural refactors cannot accidentally skip iterations.
- **TO-CPU-3 (Algebraic symmetry & deduplicated grid checks).** When verifying reflexive or symmetric properties (`compare(a, b) == compare(b, a)` in [`matching.rs`](../../../electronic-health-record-matcher-with-rust/tests/main/matching.rs)), tests MUST iterate upper-triangle pairs (`&people[i..]`) when symmetry is checked inside the loop, preserving all `N(N+1)/2` unordered pairs without duplicate self/mirrored evaluations.
- **TO-CPU-4 (Nextest for parallel unit suites; libtest awareness for shared DB).** `matcher-test-smoke`, `service-test-smoke`, and `--fast` unit suites MUST prefer `cargo-nextest` when installed for multi-core process-level parallelism, falling back explicitly to `cargo test`.

---

## 6. Front-End (Vitest, SvelteKit & Playwright) Optimization Rules

- **TO-UI-1 (Default `node` environment for non-DOM Vitest suites).** Pure TypeScript unit test files that do not require browser DOM APIs MUST declare `// @vitest-environment node` at line 1 to avoid spawning unnecessary `jsdom` environments. Files that mount components (`@testing-library/svelte`), touch `document`/`window`/`matchMedia`, or call SvelteKit helpers requiring `jsdom` (including `hooks-server.test.ts` where `redirect()` resolution failed under `node`, plus DOM/navigator suites) MUST retain `jsdom`.
- **TO-UI-2 (Coverage and production build decoupled from `--smoke`).** `ui-unit` in `--smoke` and `--fast` runs Vitest without `--coverage`, reserving `v8` coverage reporting for explicit `--coverage` verification and CI. Production bundle compilation (`pnpm build`) and Playwright e2e suites MUST be deferred to `--full` and CI.
- **TO-UI-3 (Avoid redundant `pnpm install` when `node_modules` is populated).** Local smoke runs MUST invoke `ui-lint`, `ui-check`, and `ui-unit` directly against the workspace's installed `node_modules` without re-running `pnpm install`.
- **TO-UI-4 (`PW_PORT` isolation).** Browser test invocations MUST honor `PW_PORT` (default `4183` locally, reserving `PW_PORT + 1` for theme cookie tests) so concurrent sibling repositories never collide on port `4173`.
- **TO-UI-5 (Checkout path outside `/.git/`).** Vite and Vitest suites MUST never run from a worktree situated inside `/.git/`, which prevents Vite from resolving test files and Svelte components.

---

## 7. Database, Conformance, Container & Mobile Rules

- **TO-DB-1 (Per-run scratch databases).** Local `--full` database gates MUST create an isolated `ehr_ci_<UTC>_<pid>_<random>_test` database on a throwaway Postgres 19 server (`scripts/scratch-db.sh`) and drop it on exit, preventing table-scan slowdown and duplicate-patient / list-cap collisions seen on long-lived dev databases (`LC-25`).
- **TO-DB-2 (Preflight trap checks before `--full`).** [`scripts/preflight.sh`](../../../scripts/preflight.sh) MUST verify Playwright port availability, Postgres availability, cached FHIR validator jar, Podman VM clock skew (`<= 30 s`), Podman VM RAM (`>= 16,000 MB`), and `/var` free disk (`>= 20 GB`) in ~1 s before spending build time.
- **TO-DB-3 (Sharded database gate, opt-in).** `EHR_DB_SHARDS=<n>` (1 to 9, default 1) makes `service-database.sh` list the tests after one build, split them over `n` databases on the `DB_URL` server (part 1 uses `DB_URL`'s own; the others are new, named `ehr_shard_*_test`, dropped on exit) and run the parts at once, one test at a time in each. The gate MUST fail unless every listed test ran. Without `psql` it falls back to one part. Measured 2026-12-20 on a new database, warm build, 331 tests: 103.6 s unsharded, 54.4 s with 2 shards.
- **TO-MOB-1 (Mobile unit-test smoke).** `--smoke` and `--changed` include `mobile-swift-test` and `mobile-kotlin-test` when their paths or `scripts/fetch-lily.sh` or `spec/mobile-apps/fixtures/*` change, deferring simulator `xcodebuild` (`mobile-swift-build`) and APK assembly (`mobile-kotlin-build`) to `--full` and CI.
- **TO-MOB-2 (JDK & Android SDK detection).** On macOS non-interactive shells, callers MUST keep a valid JDK >= 17 on `PATH` (e.g., SDKMAN Temurin JDK rather than `/usr/bin/java` stub) and unset invalid `JAVA_HOME` values inside [`mobile-kotlin-test.sh`](../../../scripts/gates/mobile-kotlin-test.sh) / [`mobile-kotlin-build.sh`](../../../scripts/gates/mobile-kotlin-build.sh).

---

## 8. Generator Scripts & Multi-Mirror Pre-Push Deduplication

- **TO-HOOK-1 (Single-pass status scanning).** [`scripts/generate-status.sh`](../../../scripts/generate-status.sh) MUST aggregate task counts (`- [x]` / `- [ ]` across prefixes) in a single `awk` pass rather than invoking `O(prefixes)` `grep` subprocesses.
- **TO-HOOK-2 (Git env clearing in hooks).** Scripts and hooks spawning nested `git` repositories MUST clear `$(git rev-parse --local-env-vars)` (`LC-3`) so hook environment variables never mutate the parent repository's `.git/config`.
- **TO-HOOK-3 (Smoke default & mode override in `pre-push`).** [`.githooks/pre-push`](../../../.githooks/pre-push) MUST classify `remote_sha..local_sha` changed files via `scripts/ci-changes.sh --local-projects` (plus `docs` whenever commits are pushed) and execute `sh scripts/ci-local.sh --smoke` by default (`EHR_PRE_PUSH_MODE=smoke|fast|full|off`).
- **TO-HOOK-4 (multi-mirror SHA-256 stamp deduplication).** Because `origin` pushes to three mirrors (GitHub, GitLab, CodeFloe), `pre-push` MUST compute a SHA-256 state fingerprint over `(mode, EHR_SMOKE_SCRIPT_TESTS, EHR_CI_ALLOW_SKIP, EHR_CI_KEEP_CACHE, HEAD, git status --porcelain, git diff --binary HEAD, untracked file hashes, and the untracked local private-identifiers override file hash if present)` stored alongside verified projects in `target/ci-local/pre-push.stamp`:
  - Identical consecutive mirror pushes whose needed projects are already stamped MUST skip cleanly in `< 0.1 s`;
  - If an older mirror lags behind and needs extra projects under the same state, the hook MUST execute **only** the missing delta projects and store the union;
  - Changes to tracked binary content or non-ignored untracked file content MUST invalidate the stamp even when Git reports the same path and status. The hook MUST include untracked files even when Git hides them from status by default.
  - If the hook cannot compute the fingerprint, it MUST run the selected gates without reusing or writing a stamp. A failed gate MUST invalidate the stamp, including when only the additional projects failed. `EHR_PRE_PUSH_NO_CACHE=1` forces a fresh run.
- **TO-HOOK-5 (Uncommitted-change warning).** Because local checks run against the working tree while git pushes commits, `pre-push` MUST warn when checked project directories have uncommitted tracked modifications.

---

## 9. Measured Evidence

All figures below were measured on macOS (`arm64`, 16 CPUs) after `LC-26`, `LC-22`, `LC-27`, and `LC-23` (2026-12-18; warm caches unless noted):

### 9.1 Component CPU & Wall-Time Reductions (`LC-26`)

| Target / Gate | Before | After | Reduction |
|---|---|---|---|
| `service-clippy` + `service-clippy-arithmetic` (warm) | `15.47 s + 30.71 s` real / `44.47 s` user CPU | `1.34 s + 2.03 s` real / `0.29 s` user CPU (`0` crates re-checked) | ~99.3% user CPU (~13.7× wall) |
| Alternating shell `cargo` and `ci-local.sh` (`CC` mismatch) | `55.76 s` clippy + `303.86 s` test rebuild (`267.18 s` user CPU) | `0 s` rebuild | Eliminated native `cc-rs` rebuild spike |
| `matcher-test.sh` (all 157 tests, warm) | `59.85 s` real / `23.88 s` user CPU | `4.72 s` real / `3.15 s` user CPU (`2 s` in `--fast`) | ~87% user CPU (~12.7× wall) |
| `policy::tests::invariants_hold_across_the_whole_matrix` | `23.45 s` real / `18.33 s` user CPU | `5.03 s` real / `4.34 s` user CPU (`2.26 s` nextest) | ~76% user CPU (~4.7× wall) |
| `ui-unit.sh --coverage` (740 passed, 99.33% lines / 97.41% branches) | `22.04 s` real / `33.68 s` user CPU (`62.31 s` jsdom setup) | `21.72 s` real / `18.83 s` user CPU (`32.58 s` jsdom setup) | ~44% user CPU |
| `generate-status.sh --check` | `2.49 s` | `1.24 s` | ~2.0× wall |

### 9.2 Slice & Mode Timings (`LC-27`, `LC-23`)

| Run mode | Scope | Wall time | User CPU | Sys CPU |
|---|---|---|---|---|
| `ci-local.sh --changed` (empty diff / clean tree with no target) | 0 gates | `0.0 s` | — | — |
| `EHR_CI_ONLY=matcher sh scripts/ci-local.sh --smoke` | `matcher` smoke slice | `1.73 s` | `0.93 s` | `0.76 s` |
| `EHR_CI_ONLY=docs sh scripts/ci-local.sh --smoke` | `docs` smoke slice | `3.85 s` | `2.78 s` | `0.53 s` |
| `EHR_CI_ONLY=service sh scripts/ci-local.sh --smoke` | `service` smoke slice | `6.14 s` | `13.18 s` | `4.23 s` |
| `EHR_CI_ONLY=ui sh scripts/ci-local.sh --smoke` | `ui` smoke slice | `12.19 s` | `27.35 s` | `4.40 s` |
| `sh scripts/ci-local.sh --smoke` (all 6 projects, commit `060b8ffb6`) | 20 gates (0 skipped) | `31.97 s` | `49.55 s` | `10.65 s` |
| `sh scripts/ci-local.sh --changed` (all 6 projects incl. script tests) | 26 gates (0 skipped) | `59.61 s` | `63.32 s` | `19.04 s` |
| `sh scripts/ci-local.sh --fast` (commit `060b8ffb6`) | 33 gates (0 skipped) | `106.05 s` | `67.80 s` | `23.88 s` |

- **Hosted CI savings (`LC-22`):** matcher-only pushes skipped, until the service built the matcher by path on 2026-12-25 (now only pushes to its tests and documents do), `api-db` (~4.5 min), `fhir-validator` (~2.2 min), and `container` (~14.8 min), saving ~21.5 job-minutes per push while keeping cross-project censuses in `api`; UI `src/*` edits skip `api-db` and `fhir-validator`.

---

## 10. Verification Harness & Regression Censuses

- **TO-VER-1 (Classifier census).** [`scripts/test_ci_changes.sh`](../../../scripts/test_ci_changes.sh) (`docs-ci-changes` gate) verifies fixed path classifications, `--local-projects`, `--needs-script-docs`, `#[ignore` -> `service=true`, and the automated cross-directory file-read census.
- **TO-VER-2 (Runner & smoke selection).** [`scripts/test_ci_local.sh`](../../../scripts/test_ci_local.sh) (`docs-hooks` gate) verifies `--changed` working-tree vs `HEAD~1..HEAD` vs `<base>..HEAD` vs clean empty-diff exit, `--smoke --list` omission of deferred gates, `--fail-fast`, and `--keep-going`.
- **TO-VER-3 (Mirror deduplication).** [`scripts/test_pre_push.sh`](../../../scripts/test_pre_push.sh) (`docs-hooks` gate) uses a throwaway Git repository to check four consecutive pushes, extra projects on older mirrors, retries after failures, and the `CHANGELOG.md` and `SECURITY.md` rules. It checks cache invalidation by varying one input at a time, including file contents and gate settings.
- **TO-VER-4 (Workflow parity & arithmetic fault injection).** [`scripts/check-gates.py`](../../../scripts/check-gates.py) (`docs-gates`) enforces 1:1 gate-script parity with `.github/workflows/ci.yml`. Negative check of `TO-RUST-1`: planting `10 / 2` in non-test code caused both `service-clippy-arithmetic.sh` and `matcher-clippy-arithmetic.sh` to fail with `clippy::integer_division`.

---

## 11. Deferred Work & Open Optimization Backlog

- **TO-OPEN-2 (`LC-14`): Hosted container registry / binary caching.** The API Podman build in GitHub Actions (~14.8 min) still rebuilds release dependencies from scratch when `service=true` or `ui=true`.
- **TO-OPEN-3 (Live multi-mirror remote test & live CI verification).** Multi-mirror hook deduplication was verified in throwaway local bare repositories (`test_pre_push.sh`), not against a live push to GitHub/GitLab/CodeFloe; GitHub Actions `service=false` matcher-only skips are queued for live observation on push.
- **TO-OPEN-4 (Service `[profile.test]` optimization tradeoff & `hooks-server.test.ts`).** Enabling `opt-level = 1` on the service workspace (450+ dependencies) and migrating `hooks-server.test.ts` off `jsdom` were deliberately omitted to avoid compile-time regression and SvelteKit redirect failures.
