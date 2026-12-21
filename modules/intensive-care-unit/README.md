# Intensive Care Unit

A module of the electronic-health-records repository for intensive care: the parts that are pure rules, first, then a small service and a UI over them.

**NOT FOR CLINICAL USE. No clinician has reviewed any threshold or rule here.** Milestone M0. Adult patients only. Standalone: the record does not call it (ICU-OQ-4).

| What | Where |
| --- | --- |
| Scores: SOFA (original), CAM-ICU with RASS, the ICU Liberation bundle, the validated-reading rule | [intensive-care-unit-scores-with-rust](intensive-care-unit-scores-with-rust/README.md) |
| Service: Axum and `axa`, stateless, loopback only | [intensive-care-unit-service-with-rust](intensive-care-unit-service-with-rust/README.md) |
| UI: SvelteKit 3 on the Lily Design System | [intensive-care-unit-ui-with-svelte](intensive-care-unit-ui-with-svelte/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these four first

An ICU record's worst failures are quiet ones: a missing value read as normal, a deeply sedated patient read as delirium-free, a device artefact read as a vital sign, a blank bundle read as done. Each is a rule that needs no database, so each is tested to its edges before anything is stored or drawn. The sources and what was not read are in the [specification](spec/index.md).

## Run

```sh
(cd intensive-care-unit-scores-with-rust && cargo test)
(cd intensive-care-unit-service-with-rust && cargo run)      # 127.0.0.1:1261
(cd intensive-care-unit-ui-with-svelte && pnpm install && pnpm dev)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
