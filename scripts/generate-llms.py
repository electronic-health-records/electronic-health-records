#!/usr/bin/env python3
"""Generate llms.txt and llms.json at the repository root from one table, so the two cannot drift.

    python3 scripts/generate-llms.py          # write both
    python3 scripts/generate-llms.py --check  # exit 1 if either is out of date (the docs job)

Every path in the table must exist; a missing file fails the run. Edit the table below, not the outputs.
"""
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
REPO = "https://github.com/electronic-health-records/electronic-health-records"

NAME = "Electronic Health Record"
SUMMARY = (
    "Open-source electronic health record software: a safe, append-only, audited longitudinal patient record "
    "with FHIR R4 (and read-only R5) views of part of the record, and explainable patient identity matching. A Rust matcher library, "
    "a Rust service (Axum, PostgreSQL), a SvelteKit 3 / Svelte 5 UI, and scaffolds of iOS (SwiftUI) and Android (Jetpack Compose) apps, specified in spec/. "
    "Pre-release scaffold (milestone M0): NOT FOR CLINICAL USE; do not enter real patient data; no accreditation, "
    "certification or clinical validation is claimed."
)
NOTES = [
    "The specification in spec/ and each project's spec/index.md is the source of truth; code and docs follow it. A behavioural change is one commit with a spec edit, a code edit and a test edit.",
    "One item, one commit, one push, then look at CI. Stage named files, never `git add -A`.",
    "Say plainly what is not built or not tested: every CHANGELOG.md entry states what was not done or not verified. Never weaken a guard or census test to get green.",
    "Clinical risk: a change that could alter what a clinician sees, decides or signs updates governance/clinical-safety/hazard-log.csv in the same commit. Never set a hazard to accepted or closed; only the Clinical Safety Officer does.",
    "The clinical record is append-only: no delete path for clinical data. Absent evidence is null with a reason, never zero; a missing field blocks an automatic patient link.",
    "API versioning is the Accepts-version request header on the unversioned /api path, never /api/v1. Use Podman, not Docker.",
    "Translations are machine-written until a speaker reviews them. Never claim a translation is reviewed.",
    "Never put real patient data in examples, tests or fixtures; use synthetic data.",
]
STACK = {
    "matcher": "Rust library (pure, deterministic, explainable identity matching), published as electronic-health-record-matcher",
    "service": "Rust, Axum, axa and sqlx, PostgreSQL 19, REST and FHIR R4",
    "ui": "SvelteKit 3, Svelte 5 runes, backend-for-frontend proxy",
    "ios": "Swift 6, SwiftUI, Lily Design System for Swift (a scaffold)",
    "android": "Kotlin, Jetpack Compose, Lily Design System for Kotlin (a scaffold)",
}

# (section, [(title, path, description)])
SECTIONS = [
    ("Start here", [
        ("README", "README.md", "What the project is, its subprojects, how to run the API from a fresh clone."),
        ("AGENTS", "AGENTS.md", "How work is done here: spec first, one commit per item, the gates, and the things that are easy to get wrong."),
        ("Specification index", "spec/index.md", "Entry point to the specification."),
        ("Implementation status", "spec/14-implementation-status.md", "Generated: counts of tests, routes, hazards and task boxes; it lists no features."),
        ("Schema map", "spec/schema-map.md", "Generated: every table and view the migrations create, with columns."),
        ("Data dictionary", "spec/data-quality/dictionary.md", "Generated: every field a person writes into a patient's record, with its meaning, what absence means and its rules."),
        ("Tasks", "tasks.md", "The task queue with what landed, what is open and what was not verified."),
        ("Changelog", "CHANGELOG.md", "Every change, newest first, each stating what was not done or not verified."),
    ]),
    ("Specification", [
        ("Purpose and vision", "spec/01-purpose-and-vision.md", "The problem and what this provides."),
        ("Scope", "spec/02-scope.md", "What is in and out."),
        ("Domain model", "spec/05-domain-model.md", "Entities and relationships."),
        ("Functional requirements", "spec/06-functional-requirements.md", "Numbered functional requirements."),
        ("Non-functional requirements", "spec/07-non-functional-requirements.md", "Safety, security, performance, accessibility."),
        ("Architecture", "spec/08-architecture.md", "Components and data flow."),
        ("Architecture decisions", "spec/adrs/index.md", "Fifteen decision records (Rust from a reference stack, FHIR R4, append-only, header versioning, the matcher, PostgreSQL, no token in the browser, packs as data, Podman and others), each with its source; written after the fact, unconfirmed."),
        ("API surface", "spec/09-api-surface.md", "Routes, versioning by header, error bodies."),
        ("Conformance and permissions", "spec/conformance.md", "Generated: what the FHIR endpoints do, and which roles may read or change each kind of record."),
        ("Persistence", "spec/10-persistence.md", "Append-only tables and audit triggers."),
        ("Testing strategy", "spec/11-testing-strategy.md", "Gates, census tests, oracles."),
        ("Test optimizations", "spec/tests/optimizations/index.md", "Normative rules for smoke-first gates, Clippy fingerprint sharing, pure-CPU speed-ups, Vitest Node isolation, path classification, and 4-mirror pre-push deduplication (TO)."),
        ("Containerization with Podman", "spec/containerization-with-podman/project.md", "Rootless Podman, FROM scratch runtimes, supply-chain inventory, scanning, signed OCI archives and independence tests (PD-1 to PD-6)."),
        ("Compliance", "spec/12-compliance.md", "The regulatory position and what is not claimed."),
        ("Benchmark", "spec/benchmark.md", "Where the repository stands against open-source EHR and FHIR systems."),
        ("Closed-loop referral (draft)", "spec/interoperability/closed-loop-referral.md", "A draft referral state model and the unmatched-outcome design; an unreviewed proposal, which the referral store and routes follow."),
        ("Protected information", "spec/access-control/protected-information.md", "Especially sensitive information and every route it can leak by; built only in part, as labels on six lists."),
        ("System quality attributes", "docs/index.md", "Twelve pages on quality attributes, from ISO/IEC 25010:2023."),
        ("Duties and rights", "docs/duties-and-rights/index.md", "Who may write, share, see and remove a health record, patient or provider, in 71 countries and territories, with sources by region; not legal advice, unreviewed."),
        ("Tutorials", "docs/tutorials/index.md", "Eight tutorials run as written: match two records; run the whole record locally with made-up patients; a duplicate, a merge and the audit trail; emergency access and its review; the patient's own view; a patient arrives by HL7 v2; exploring the API; the record as FHIR."),
        ("Style", "STYLE.md", "How code and documents are written, by language, and which gate holds each rule or that only review does."),
        ("Testing workshop", "docs/testing-workshop/index.md", "Five hands-on labs: a matcher test about missing data, the domain crate's tests, a census test caught failing, a database test, and the UI's unit and browser tests."),
        ("Learning FHIR", "docs/learning/fhir.md", "A path for a developer new to FHIR R4: what to read, tutorial 8, and exercises against this server."),
        ("Rust patterns for clinical software", "docs/learning/rust-healthcare.md", "Ten rules the code keeps (missing is not zero, no panics, checked arithmetic, strict parsing, no values in logs, append-only, census tests), each with where it is and what holds it."),
        ("Adoption", "spec/adoption/index.md", "What a buyer asks before adoption, where each answer is, and its state; no claim of compliance."),
        ("European Health Data Space", "spec/adoption/european-health-data-space.md", "Regulation (EU) 2025/327 read for what it asks of an EHR system, with Annex II set against this repository; not legal advice."),
        ("Cyber Resilience Act", "spec/adoption/cyber-resilience-act.md", "Where the project stands under Regulation (EU) 2024/2847, and what it offers a downstream manufacturer; not legal advice."),
        ("EN 301 549", "spec/adoption/en-301-549.md", "The clauses of EN 301 549 (V3.2.1 and V4.1.1) that apply to the web UI and the mobile apps beside WCAG, and whether a test covers each; no conformance stated."),
        ("DTAC answers", "spec/adoption/dtac-answers.md", "Draft answers to the NHS DTAC form 2.0 (24 February 2026) that the software can support, with the manufacturer's and deployer's questions marked as theirs; unreviewed."),
        ("NIS2 supplier answers", "spec/adoption/nis2-supplier-answers.md", "What a hospital's assessor would ask of this project under Directive (EU) 2022/2555, each answer with a file or 'not offered'; not legal advice."),
        ("The newcomer's path", "spec/newcomers.md", "What a newcomer is offered, and the tests and rules that keep it working."),
        ("Roadmap", "spec/15-roadmap.md", "Milestones M0 onward."),
        ("Open questions", "spec/16-open-questions.md", "Decisions that need a maintainer, a clinician or the Clinical Safety Officer."),
        ("Plan", "plan.md", "The long plan behind the task queue."),
    ]),
    ("Subprojects", [
        ("Matcher AGENTS", "electronic-health-record-matcher-with-rust/AGENTS.md", "Working in the matching library."),
        ("Matcher spec", "electronic-health-record-matcher-with-rust/spec/index.md", "What the matcher does and refuses."),
        ("Revenue cycle management AGENTS", "modules/revenue-cycle-management-service/revenue-cycle-management/AGENTS.md", "Working in the standalone billing library."),
        ("Revenue cycle management spec", "modules/revenue-cycle-management-service/revenue-cycle-management/spec/index.md", "What the billing library does; the record does not use it."),
        ("Revenue cycle management service spec", "modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust/spec/index.md", "The billing library over REST; stateless, with no sign-in."),
        ("Revenue cycle management UI spec", "modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte/spec/index.md", "Three pages over the billing service."),
        ("Clinical decision support AGENTS", "modules/clinical-decision-support/AGENTS.md", "Working in the standalone decision support module."),
        ("Clinical decision support spec", "modules/clinical-decision-support/spec/index.md", "NEWS2, rules as data, a CDS Hooks service and a UI; the record does not use it, and no clinician has reviewed it."),
        ("Intensive care unit AGENTS", "modules/intensive-care-unit/AGENTS.md", "Working in the standalone intensive care module."),
        ("Laboratory spec", "modules/laboratory/spec/index.md", "A standalone module of pure rules with no clinical content built in; the record does not use it."),
        ("Pharmacy spec", "modules/pharmacy/spec/index.md", "A standalone module of pure rules with no clinical content built in; the record does not use it."),
        ("Emergency department spec", "modules/emergency-department/spec/index.md", "A standalone module of pure rules with no clinical content built in; the record does not use it."),
        ("Operating theatre spec", "modules/operating-theatre/spec/index.md", "A standalone module of pure rules with no clinical content built in; the record does not use it."),
        ("Maternity neonatal spec", "modules/maternity-neonatal/spec/index.md", "A standalone module of pure rules with no clinical content built in; the record does not use it."),
        ("Paediatrics spec", "modules/paediatrics/spec/index.md", "A standalone module of pure rules with no clinical content built in; the record does not use it."),
        ("Task management spec", "modules/task-management/spec/index.md", "A standalone module of pure rules with no clinical content built in; the record does not use it."),
        ("Care pathway AGENTS", "modules/care-pathway/AGENTS.md", "Working in the standalone care pathway registry: matcher, service, UI."),
        ("Care pathway spec", "modules/care-pathway/spec/index.md", "A registry of clinical care pathway identities with explainable duplicate matching; the record does not use it."),
        ("Patient flow spec", "modules/patient-flow/spec/index.md", "A standalone module of pure rules with no clinical content built in; the record does not use it."),
        ("Vaccinations spec", "modules/vaccinations/spec/index.md", "Pure rules, and the UK's published childhood schedule, unreviewed; the record uses them."),
        ("Nutrition spec", "modules/nutrition/spec/index.md", "Pure rules, and the published GLIM criteria for malnutrition, unreviewed."),
        ("Oncology spec", "modules/oncology/spec/index.md", "Pure rules, no clinical content: whether a cycle of treatment may start, and a lifetime dose."),
        ("Histology spec", "modules/histology/spec/index.md", "Pure rules, no clinical content: which specimen a slide came from, and whether a container is the one asked for."),
        ("Pathology spec", "modules/pathology/spec/index.md", "Pure rules, no clinical content: whether a report is complete, which version counts, and who read an older one."),
        ("Gerontology spec", "modules/gerontology/spec/index.md", "Pure rules, no clinical content: a share of deficits with its range, and a change in what somebody can do."),
        ("Psychology spec", "modules/psychology/spec/index.md", "Pure rules, no clinical content: a questionnaire's score, the answers that need somebody now, and a change between two scores."),
        ("Radiology spec", "modules/radiology/spec/index.md", "Pure rules, no clinical content: the questions before a scan, the side, and whether an urgent finding reached somebody."),
        ("Neurology spec", "modules/neurology/spec/index.md", "Pure rules, no clinical content: a time window from when somebody was last well, and an examination with parts nobody could test."),
        ("Virology spec", "modules/virology/spec/index.md", "Pure rules, no clinical content: what a negative test means, and a change in viral load."),
        ("Haematology spec", "modules/haematology/spec/index.md", "Pure rules, no clinical content: a blood group confirmed by two samples, and the last check of a unit of blood."),
        ("Gynaecology spec", "modules/gynaecology/spec/index.md", "Pure rules, no clinical content: whether somebody may be pregnant, and when screening is next due."),
        ("Urology spec", "modules/urology/spec/index.md", "Pure rules, no clinical content: stents and catheters that must come out, and the other kidney before one is operated on."),
        ("Nephrology spec", "modules/nephrology/spec/index.md", "Pure rules, no clinical content: a rise in a kidney marker from somebody's own usual value, and when dialysis was last done in full."),
        ("Physiology spec", "modules/physiology/spec/index.md", "Pure rules, no clinical content: whether a measurement of the body can be used, and a fall in a value on standing up."),
        ("Kinesiology spec", "modules/kinesiology/spec/index.md", "Pure rules, no clinical content: a joint compared with the other side, and what somebody may not do yet."),
        ("Immunology spec", "modules/immunology/spec/index.md", "Pure rules, no clinical content: an allergy label that stands until it is removed for a reason, and defences weakened by treatment."),
        ("Dermatology spec", "modules/dermatology/spec/index.md", "Pure rules, no clinical content: a mark on the skin compared with last time, and whether this is the place that was biopsied."),
        ("Ophthalmology spec", "modules/ophthalmology/spec/index.md", "Pure rules, no clinical content: sight compared with last time, and the last check of a lens before it goes into an eye."),
        ("Gastroenterology spec", "modules/gastroenterology/spec/index.md", "Pure rules, no clinical content: whether \"nothing found\" came from a whole examination, and whether a feeding tube may be used."),
        ("Cardiology spec", "modules/cardiology/spec/index.md", "Pure rules, no clinical content: two blood samples compared for a change, and a medicine that must go on while a stent is new."),
        ("Endocrinology spec", "modules/endocrinology/spec/index.md", "Pure rules, no clinical content: a glucose reading and the check after a low one, and whether somebody may depend on steroid medicine."),
        ("Otolaryngology spec", "modules/otolaryngology/spec/index.md", "Pure rules, no clinical content: whether somebody breathes only through an opening in the neck, and hearing compared with last time."),
        ("Neonatology spec", "modules/neonatology/spec/index.md", "Pure rules, no clinical content: the age of a baby born early, and a limit that depends on the age in hours."),
        ("Rheumatology spec", "modules/rheumatology/spec/index.md", "Pure rules, no clinical content: the time between two doses of a medicine that is not taken daily, and the blood tests before the next supply."),
        ("Anaesthetics spec", "modules/anaesthetics/spec/index.md", "Pure rules, no clinical content: how long somebody has gone without food and drink, and how much local anaesthetic they have had from everyone."),
        ("Obstetrics spec", "modules/obstetrics/spec/index.md", "Pure rules, no clinical content: the blood that a woman has lost, added up, and how far a pregnancy is from the one agreed due date."),
        ("Geriatrics spec", "modules/geriatrics/spec/index.md", "Pure rules, no clinical content: whether blood pressure falls on standing, and how much the medicines somebody takes add up to."),
        ("Physical therapy spec", "modules/physical-therapy/spec/index.md", "Pure rules, no clinical content: the warning signs asked about before treatment, and whether there is enough help to move somebody."),
        ("Hormone therapy spec", "modules/hormone-therapy/spec/index.md", "Pure rules, no clinical content: whether a hormone that must not be taken alone has its companion, and whether a blood sample was taken at the right time."),
        ("Occupational therapy spec", "modules/occupational-therapy/spec/index.md", "Pure rules, no clinical content: whether the equipment that somebody needs at home is there before they go, and whether a splint may stay on."),
        ("Speech therapy spec", "modules/speech-therapy/spec/index.md", "Pure rules, no clinical content: what a trial of swallowing showed, and whether somebody's yes and no can be relied on."),
        ("Respiratory therapy spec", "modules/respiratory-therapy/spec/index.md", "Pure rules, no clinical content: oxygen saturation against the range prescribed for this person, and whether an oxygen cylinder lasts the journey."),
        ("Cognitive behaviour therapy spec", "modules/cognitive-behaviour-therapy/spec/index.md", "Pure rules, no clinical content: whether somebody was asked about harming themselves and what came of it, and sessions missed in a row."),
        ("Chemotherapy spec", "modules/chemotherapy/spec/index.md", "Pure rules, no clinical content: an ordered dose against the one worked out from weight or body surface, and whether a medicine may be given this way."),
        ("Radiotherapy spec", "modules/radiotherapy/spec/index.md", "Pure rules, no clinical content: whether the next treatment of a course may be given, and radiation that a part of the body has had before."),
        ("Immunotherapy spec", "modules/immunotherapy/spec/index.md", "Pure rules, no clinical content: whether a new symptom can come from immunotherapy months ago, and whether somebody may leave after an injection."),
        ("Acupuncture spec", "modules/acupuncture/spec/index.md", "Pure rules, no clinical content: whether every needle that went in came out, and points to leave alone for this person."),
        ("Intensive care unit spec", "modules/intensive-care-unit/spec/index.md", "SOFA, CAM-ICU, the ICU Liberation bundle and validated readings, as a library, a service and a UI; the record does not use it."),
        ("Patient administration AGENTS", "modules/patient-administration-system/AGENTS.md", "Working in the standalone patient administration module."),
        ("Patient administration spec", "modules/patient-administration-system/spec/index.md", "Appointments, waiting lists and reminders; administrative, not clinical; the record does not call it."),
        ("Service AGENTS", "electronic-health-record-service-with-rust/AGENTS.md", "Working in the record's service."),
        ("Service spec", "electronic-health-record-service-with-rust/spec/index.md", "What the service does, row by row."),
        ("UI AGENTS", "electronic-health-record-ui-with-svelte/AGENTS.md", "Working in the SvelteKit UI."),
        ("UI spec", "electronic-health-record-ui-with-svelte/spec/index.md", "What each page does."),
        ("Mobile apps contract", "spec/mobile-apps/index.md", "What the iOS and Android apps share: direct /api calls, PKCE sign-in, nothing kept on the device."),
        ("iOS app AGENTS", "electronic-health-record-mobile-app-with-swift/AGENTS.md", "Working in the SwiftUI app."),
        ("Android app AGENTS", "electronic-health-record-mobile-app-with-kotlin/AGENTS.md", "Working in the Jetpack Compose app."),
    ]),
    ("Clinical safety and governance", [
        ("Hazard log", "governance/clinical-safety/hazard-log.csv", "The hazard log (never edit a status to accepted or closed)."),
        ("Risk management plan", "governance/clinical-safety/risk-management-plan.md", "How hazards are managed."),
        ("Intended use", "governance/clinical-safety/intended-use.md", "A draft of what the software is for and must not be used for, unsigned."),
        ("Risk criteria", "governance/clinical-safety/risk-criteria.md", "What each rating means, proposed and not approved."),
        ("Safety concerns", "governance/clinical-safety/safety-concerns.md", "Reporting that the software could harm a patient."),
        ("Governance", "GOVERNANCE.md", "How decisions are made."),
        ("Security policy", "SECURITY.md", "Reporting a vulnerability."),
    ]),
    ("Agent skill", [
        ("Skill", "electronic-health-record-skill/SKILL.md", "A skill for agents working in this repository."),
    ]),
]
OPTIONAL = [
    ("Contributing", "CONTRIBUTING.md", "How to contribute."),
    ("Code of conduct", "CODE_OF_CONDUCT.md", "Contributor Covenant 2.1 and how to report."),
    ("AI statement", "AI_STATEMENT.md", "How AI is used in this project."),
    ("RFC", "RFC.md", "Request for comments."),
    ("News", "NEWS.md", "Project news."),
    ("Maintainers", "MAINTAINERS.md", "Who maintains this."),
]
COMMANDS = {
    "local smoke (changed only)": "sh scripts/ci-local.sh --changed",
    "matcher": "cd electronic-health-record-matcher-with-rust && cargo fmt --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test",
    "revenue cycle management": "EHR_CI_ONLY=rcm sh scripts/ci-local.sh --fast",
    "clinical decision support": "EHR_CI_ONLY=cds sh scripts/ci-local.sh --fast",
    "patient administration": "EHR_CI_ONLY=pas sh scripts/ci-local.sh --fast",
    "service": "cd electronic-health-record-service-with-rust && cargo fmt --check && cargo clippy --all-targets --all-features -- -D warnings && cargo test",
    "service database tests": "TEST_DB_PORT=5543 TEST_REDIS_PORT=6390 podman compose -f compose.test.yaml up -d --wait, then DB_URL=postgres://loco:loco@localhost:5543/electronic_health_record_test cargo test -- --ignored --test-threads=1",
    "ui": "cd electronic-health-record-ui-with-svelte && pnpm run check && pnpm exec vitest run && PW_PORT=4183 CI=true pnpm exec playwright test",
    "mobile": "sh scripts/gates/mobile-swift-test.sh && sh scripts/gates/mobile-swift-build.sh && sh scripts/gates/mobile-kotlin-test.sh && sh scripts/gates/mobile-kotlin-build.sh",
    "docs": "python3 scripts/check-links.py . && sh scripts/generate-status.sh --check && python3 scripts/generate-llms.py --check && python3 scripts/check-hazard-log.py",
}


def link(path: str) -> str:
    if not (ROOT / path).exists():
        sys.exit(f"generate-llms: {path} does not exist; fix the table in scripts/generate-llms.py")
    return f"{REPO}/blob/main/{path}"


def txt() -> str:
    out = [f"# {NAME}", "", f"> {SUMMARY}", ""]
    out += [f"- {n}" for n in NOTES] + [""]
    for section, links in SECTIONS:
        out += [f"## {section}", ""]
        out += [f"- [{t}]({link(p)}): {d}" for t, p, d in links] + [""]
    out += ["## Optional", ""] + [f"- [{t}]({link(p)}): {d}" for t, p, d in OPTIONAL] + [""]
    out += ["## Commands", ""] + [f"- {k}: `{v}`" for k, v in COMMANDS.items()]
    return "\n".join(out) + "\n"


def as_json() -> str:
    def item(t, p, d):
        return {"title": t, "url": link(p), "path": p, "description": d}

    doc = {
        "name": NAME,
        "summary": SUMMARY,
        "repository": REPO,
        "status": "pre-release scaffold (M0); not for clinical use",
        "stack": STACK,
        "notes": NOTES,
        "sections": [{"name": s, "links": [item(*l) for l in links]} for s, links in SECTIONS],
        "optional": [item(*l) for l in OPTIONAL],
        "commands": COMMANDS,
    }
    return json.dumps(doc, indent=2, ensure_ascii=False) + "\n"


def main() -> None:
    outputs = {"llms.txt": txt(), "llms.json": as_json()}
    if "--check" in sys.argv:
        stale = [n for n, body in outputs.items() if not (ROOT / n).exists() or (ROOT / n).read_text() != body]
        if stale:
            sys.exit(f"{', '.join(stale)} out of date: run python3 scripts/generate-llms.py")
        print("llms.txt and llms.json are up to date")
        return
    for name, body in outputs.items():
        (ROOT / name).write_text(body)
        print(f"wrote {name} ({len(body)} bytes)")


if __name__ == "__main__":
    main()
