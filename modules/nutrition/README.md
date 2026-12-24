# Nutrition

A module of the electronic-health-records repository: the parts that are pure rules, first, before any screen or storage exists.

**NOT FOR CLINICAL USE. No clinician has reviewed any rule or figure here.** It holds the GLIM criteria for malnutrition, copied from published documents that [the specification](spec/index.md) names with their licences. Milestone M0. The record uses the criteria and the weight rule (EM-3), as a library, and none of the rest.

| What | Where |
| --- | --- |
| The rules (pure Rust library, serde only) | [nutrition-safety-with-rust](nutrition-safety-with-rust/README.md) |
| Specification | [spec/index.md](spec/index.md) |
| Backlog | [tasks.md](tasks.md) |
| Hazards | [governance/clinical-safety/hazard-log.csv](governance/clinical-safety/hazard-log.csv) |

## Why these first

Poor nutrition is easy to miss, because what is missing looks like nothing wrong: a question left blank in a screening, a meal nobody wrote down, an allergy nobody asked about, a tube nobody checked. This module starts with the rules that need no database, and each says so when it does not know.

## Run

```sh
(cd nutrition-safety-with-rust && cargo test)
python3 scripts/check-hazard-log.py .
```

## Licence

Any one of eight, or custom terms: [`LICENSE.md`](LICENSE.md).
