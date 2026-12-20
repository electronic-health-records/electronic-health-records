# AGENTS.md — Clinical Decision Support

Entry point for AI coding agents in `modules/clinical-decision-support`, which stands alone inside the
electronic-health-records repository. Four projects live here; each has its own `AGENTS.md`.

| Project | Directory |
| --- | --- |
| NEWS2 (pure Rust library, the score alone) | [clinical-decision-support-news2-with-rust](clinical-decision-support-news2-with-rust/AGENTS.md) |
| Engine (pure Rust library, uses NEWS2) | [clinical-decision-support-engine-with-rust](clinical-decision-support-engine-with-rust/AGENTS.md) |
| Service (Axum, axa, CDS Hooks 2.0) | [clinical-decision-support-service-with-rust](clinical-decision-support-service-with-rust/AGENTS.md) |
| UI (SvelteKit 3, Svelte 5, Lily Design System) | [clinical-decision-support-ui-with-svelte](clinical-decision-support-ui-with-svelte/AGENTS.md) |

Rust 1.100.1 (pinned), Node 26, pnpm. **NOT FOR CLINICAL USE.** Milestone M0.

## How work is done here

1. **Spec first.** `spec/` is the source of truth. A behavioural change is one commit with a spec edit, a code edit and a
   test edit ([spec-driven development](agents/spec-driven-development.md)).
2. **One item, one commit.** Stage named files, never `git add -A`.
3. **Say plainly what is not built or not tested**, in every `CHANGELOG.md` entry. Never weaken a test to get green.
4. **Clinical risk.** Almost everything here changes what a clinician sees. Update
   `governance/clinical-safety/hazard-log.csv` in the same commit. Never set a hazard to `accepted` or `closed`: only a
   Clinical Safety Officer does.
5. **Clinical content needs a source that you read.** Never write a threshold, code or dose from memory. Cite the
   document, test both edges of every band, and leave `reviewed_by` empty unless a named clinician reviewed it
   ([knowledge](agents/knowledge.md)).
6. **Run the gates**: `sh scripts/ci-local.sh` (or `--fast`, without the browser tests). After adding a test, a hazard or
   a task: `python3 scripts/generate-status.py`.

## Things that are easy to get wrong

- **Unknown is not false.** Missing, stale, untimed, conflicting or wrong-unit evidence is unknown, with a reason. It is
  never zero, never normal and never safe. Units are never converted and values never rounded.
- **The newest reading or none.** When the newest is unusable, an older one does not take its place.
- **No message is not reassurance.** Say in `usageRequirements` what silence does not mean.
- **Every resource must be about the patient in context**, or the whole request is refused.
- A refusal or log line names a field and a reason, never a patient's value or identifier.
- The service listens on loopback only until callers are authenticated (SE-1). Do not relax that check.
- The native API is versioned by the `Accepts-version` header. Never add `/api/v1`.
- The engine has no clock: the service passes ages and times in.
- The UI's browser tests start the real service with `cargo run`, on ports 4193 and 4194 (`PW_PORT`, `PW_API_PORT`).
- The Clinical Safety Officer is a site's own setting (`CDS_CLINICAL_SAFETY_OFFICER`). Never put a name in the repository.
- The repository's own workflow, hooks and `scripts/ci-local.sh` run these gates as `cds-*` (`EHR_CI_ONLY=cds sh scripts/ci-local.sh --fast` from its
  root). `rust-toolchain.toml` here must name the version the root's does.
- Use Podman, not Docker, when containers come.
