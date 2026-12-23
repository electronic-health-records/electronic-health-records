# AGENTS.md — Care Pathway

> **In this repository** (copied from another repository, 2026-12-21): some things this document names are not here: the shared `agents/share/*` documents, the authentication entity, the link graph and the sibling entities. [What is present, and what the service does without the rest](spec/this-repository.md).

Entry point for AI coding agents in `modules/care-pathway`, which stands alone inside the electronic-health-records repository. Six projects live here; each has its own `AGENTS.md` where it had one.

| Project | Directory |
| --- | --- |
| Matcher (pure Rust library) | [care-pathway-matcher-with-rust](care-pathway-matcher-with-rust/AGENTS.md) |
| Service (Axum, `axa`, PostgreSQL) | [care-pathway-service-with-rust](care-pathway-service-with-rust/AGENTS.md) |
| UI (SvelteKit, Svelte 5) | [care-pathway-ui-with-svelte](care-pathway-ui-with-svelte/AGENTS.md) |
| Vendored: `EntityRef`, keyed integrity MACs, PASETO verification | [entity-ref-with-rust](entity-ref-with-rust), [integrity-mac-with-rust](integrity-mac-with-rust), [authentication-verifier-with-rust](authentication-verifier-with-rust) |

Rust 1.100.1 (pinned), Node 26, pnpm, Podman. **NOT FOR CLINICAL USE.**

## How work is done here

1. **Spec first.** [`spec/index.md`](spec/index.md) and each project's `spec/` are the source of truth. A behavioural change is one commit with a spec edit, a code edit and a test edit.
2. **One item, one commit.** Stage named files, never `git add -A`.
3. **Say plainly what is not built or not tested**, in every `CHANGELOG.md` entry. Never weaken a test to get green.
4. **Clinical risk.** A wrong match or a wrong mask changes what a clinician sees. Update `governance/clinical-safety/hazard-log.csv` in the same commit. Never set a hazard to `accepted` or `closed`: only a Clinical Safety Officer does.
5. **Run the gates**: from the repository root, `sh scripts/ci-local.sh --changed` (project `cpw`).

## Things that are easy to get wrong

- **This was copied from another repository.** Its documents link to files of that repository (`agents/share/*`, the project-root `AGENTS.md`, other services such as `authentication-service` and `link-graph`) that are not here. Those links were turned into plain text; do not restore them. The service's docs still describe a federation of services (a stitched journey, a link graph, an event bus) of which only this one is present.
- **The vendored libraries are copies**, with their `src`, `benches` and manifests only, not their integration tests or specs. Their unit and doc tests run in `cpw-rust-test`, all but one, which reads example policies that were not copied. Change them here only on purpose; the originals are in the `main-x-service` repository.
- **The service's database suites (about 130 tests) are `#[ignore]`d** and need PostgreSQL. Gate `cpw-database` runs them on a throwaway PostgreSQL 19, in `ci-local.sh --full` and in CI (AD-40): `sh scripts/gates/cpw-database.sh [test name]` from the repository root.
- **The matcher's weights and thresholds are unreviewed.** Do not change one without a source and the hazard log (H-001, H-002).
- Use Podman, not Docker. The container file is `Containerfile`.
- API versioning is the `Accepts-version` header, never a path segment.
- Translations are machine-written until a speaker reviews them. Never claim a translation is reviewed.
- `scripts/check-hazard-log.py` is a copy of the repository's, with git reads relative to this directory; run it from here.
