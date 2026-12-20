# Spec-driven development

One commit carries the specification, the code and the test. Each project's `spec/` rules its internals; the entity
[`spec/`](../spec/index.md) rules the contract between them. If they disagree, open a task; never silently rewrite one.

| You are changing… | Update… |
|---|---|
| A score or a rule | NEWS2 or engine spec; hazard log; a test at both edges of every band |
| Which FHIR data is read, or how | service spec; hazard log |
| A route or status code | [`spec/09-api-surface.md`](../spec/09-api-surface.md) |
| `Observations`, `News2` or `Facts` | NEWS2 or engine spec; `src/lib/news2.ts` in the UI |
| What is built | `python3 scripts/generate-status.py` |
