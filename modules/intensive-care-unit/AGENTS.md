# AGENTS.md — Intensive Care Unit

Entry point for AI coding agents in `modules/intensive-care-unit`, which stands alone inside the electronic-health-records repository. Three projects live here; each has its own `AGENTS.md`.

| Project | Directory |
| --- | --- |
| Scores (pure Rust library: SOFA, CAM-ICU, the ICU Liberation bundle, the flowsheet rule) | [intensive-care-unit-scores-with-rust](intensive-care-unit-scores-with-rust/AGENTS.md) |
| Service (Axum, axa; stateless, no sign-in, loopback only) | [intensive-care-unit-service-with-rust](intensive-care-unit-service-with-rust/AGENTS.md) |
| UI (SvelteKit 3, Svelte 5, Lily Design System) | [intensive-care-unit-ui-with-svelte](intensive-care-unit-ui-with-svelte/AGENTS.md) |

Rust 1.100.1 (pinned), Node 26, pnpm. **NOT FOR CLINICAL USE.** Milestone M0. Adult patients only.

## How work is done here

1. **Spec first.** [`spec/index.md`](spec/index.md) and the crate's spec are the source of truth. A behavioural change is one commit with a spec edit, a code edit and a test edit.
2. **One item, one commit.** Stage named files, never `git add -A`.
3. **Say plainly what is not built or not tested**, in every `CHANGELOG.md` entry. Never weaken a test to get green.
4. **Clinical risk.** Almost everything here changes what a clinician sees. Update `governance/clinical-safety/hazard-log.csv` in the same commit. Never set a hazard to `accepted` or `closed`: only a Clinical Safety Officer does.
5. **Clinical content needs a source that you read.** Never write a threshold from memory. Cite the document, test both edges, and say what you did not read.
6. **Run the gates**: from the repository root, `sh scripts/ci-local.sh --changed` (project `icu`), or by hand in the crate directory.

## Things that are easy to get wrong

- Absent evidence is `None`, never zero; a patient who cannot be roused is Unassessable, never Negative; a blank bundle element is Unrecorded, never done; a device reading is not a charted value.
- The original SOFA is not SOFA-2 (2025).
- A blank form field is never 0, false or done (H-010); an outage is never an empty result (H-011). The rules live in the scores crate only; the service and UI decode and show.
- The service listens on loopback only (`ICU_BIND`, default 1261) until callers are authenticated. The UI's browser tests start the real service on ports 4203 and 4204 (`PW_PORT`, `PW_API_PORT`).
- The API is versioned by the `Accepts-version` header; never add `/api/v1`.
- `scripts/check-hazard-log.py` is a copy of the repository's, with git reads relative to this directory (`ref:./path`); run it from here.
- Translations are machine-written until a speaker reviews them. Never claim a translation is reviewed.
