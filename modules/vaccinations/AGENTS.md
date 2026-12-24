# AGENTS.md — Vaccinations

Entry point for AI coding agents in `modules/vaccinations`, which the record's service uses as a library (RC-5): a change here can change what the record shows. One project lives here: [vaccination-safety-with-rust](vaccination-safety-with-rust/AGENTS.md).

Rust 1.100.1 (pinned). **NOT FOR CLINICAL USE.** Milestone M0.

## How work is done here

1. **Spec first.** [`spec/index.md`](spec/index.md) and the crate's spec are the source of truth. A behavioural change is one commit with a spec edit, a code edit and a test edit.
2. **One item, one commit.** Stage named files, never `git add -A`.
3. **Say plainly what is not built or not tested**, in every `CHANGELOG.md` entry. Never weaken a test to get green.
4. **Clinical risk.** Almost everything here changes what a clinician sees. Update `governance/clinical-safety/hazard-log.csv` in the same commit. Never set a hazard to `accepted` or `closed`: only a Clinical Safety Officer does.
5. **No clinical content from memory.** Clinical figures live in `src/content` only (the UK routine childhood schedule, the questions before a dose and the storage range), each copied from a published document that it names; the rules take them, or the caller's, as data. Do not add or change one unless you read its source and its licence; cite the document and its edition, test both edges, and say what you did not read. `reviewed_by` is a clinician's to set.
6. **Run the gates**: from the repository root, `sh scripts/ci-local.sh --changed` (project `mods`), or by hand in the crate directory.

## Things that are easy to get wrong

- Absent is `None` or Unknown, never zero, normal, clear or done. See the hazards.
- `scripts/check-hazard-log.py` is a copy of the repository's, with git reads relative to this directory (`ref:./path`); run it from here.
- Translations are machine-written until a speaker reviews them. Never claim a translation is reviewed.
