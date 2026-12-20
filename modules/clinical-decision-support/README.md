# Clinical Decision Support

Open-source clinical decision support: explainable rules served through CDS Hooks 2.0. Every message names its source,
shows what it looked at, and says when it does not know.

> **Pre-release scaffold. Not for clinical use. Do not enter real patient data.** No clinician has reviewed anything
> here, and the service does not authenticate its callers, so it listens on the local machine only. What is built:
> [`spec/14-implementation-status.md`](spec/14-implementation-status.md).

It lives in the electronic-health-records repository, in `modules/clinical-decision-support`, and stands alone: the
record does not depend on it. The record's plan leaves decision support to external CDS Hooks services; this is meant to
be one.

| Subproject | What it is | Run | Test |
|---|---|---|---|
| [`clinical-decision-support-news2-with-rust`](clinical-decision-support-news2-with-rust) | Pure Rust library: the NEWS2 score, explained; depends on serde alone | a library; see its README | `cargo test` |
| [`clinical-decision-support-engine-with-rust`](clinical-decision-support-engine-with-rust) | Pure Rust library: NEWS2 from that crate, an exact-code allergy check, and rules as data in three-valued logic | `cargo run -- news2 observations.json` | `cargo test` |
| [`clinical-decision-support-service-with-rust`](clinical-decision-support-service-with-rust) | Axum and axa service: CDS Hooks 2.0 and a small native API | `cargo run` | `cargo test` |
| [`clinical-decision-support-ui-with-svelte`](clinical-decision-support-ui-with-svelte) | SvelteKit 3 and Lily Design System UI: what the service knows, and a NEWS2 calculator | `pnpm install && pnpm dev` | `pnpm test`, `pnpm test:e2e` |

## Try it

Needs Rust ([`rust-toolchain.toml`](rust-toolchain.toml) pins it), Node 26 and pnpm.

```sh
(cd clinical-decision-support-service-with-rust && cargo run)                # 127.0.0.1:1251
curl -s http://127.0.0.1:1251/cds-services
curl -s http://127.0.0.1:1251/api/news2 -H 'content-type: application/json' \
  -d '{"age_years":40,"respiration_rate":22,"pulse":115}'
(cd clinical-decision-support-ui-with-svelte && pnpm install && pnpm dev) # in a second terminal, then open the address it prints
```

That second call has missing values, so it answers with no total, the reason for each gap, and the score the patient
cannot be below.

## How the parts fit

```mermaid
flowchart LR
  ehr["Electronic health record: the CDS Hooks client"]
  person(["Reader"])
  ui["UI: SvelteKit, server-rendered"]
  service["Service: CDS Hooks and native API"]
  engine["Engine: pure library"]
  news2["NEWS2: pure library"]
  rules[("knowledge/: rules as data")]
  file[("Feedback file: append-only")]
  ehr -- "hook and prefetched FHIR R4" --> service
  service -- cards --> ehr
  ehr -- feedback --> service
  person --> ui --> service --> engine --> news2
  rules --> service
  service --> file
```

## Where things live

- [`spec/`](spec/index.md): the living specification.
- [`plan.md`](plan.md): research and decisions, with sources. [`tasks.md`](tasks.md): the backlog.
- [`knowledge/`](knowledge/README.md): rules as data.
- [`governance/`](governance/clinical-safety/hazard-log.csv): hazard log and risk management plan.
- [`agents/`](agents/index.md) and [`AGENTS.md`](AGENTS.md): guidance for AI agents.

## About the project

[Contributing](CONTRIBUTING.md) · [Governance](GOVERNANCE.md) · [Maintainers](MAINTAINERS.md) · [Security](SECURITY.md) ·
[Changelog](CHANGELOG.md) · [Request for comments](RFC.md) · [AI statement](AI_STATEMENT.md) · [How to cite](CITATION.cff)

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).

SPDX expression: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0 OR CECILL-B`.

NEWS2 is the work of the Royal College of Physicians: [third-party material](spec/17-references.md#third-party-material).
