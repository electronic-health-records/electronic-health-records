## 9. API Surface

| Route | Does |
|---|---|
| `GET /cds-services` | CDS Hooks discovery |
| `POST /cds-services/{id}` | Call a service: `news2-patient-view`, `allergy-same-code-order-sign` |
| `POST /cds-services/{id}/feedback` | What became of a card |
| `GET /api/site` | What this deployment says of itself: its Clinical Safety Officer, or null |
| `GET /api/knowledge` | Every piece of knowledge with its source |
| `POST /api/news2` | Score a set of observations |
| `POST /api/rules/{id}/evaluate` | Evaluate a data rule against facts |
| `GET /_health/live`, `/_health/ready`, `/_health/startup` | Health |

CDS Hooks fixes the first three paths. The native `/api` is versioned by the `Accepts-version` request header (`1`, `1.0`
or absent), never by the path; the answer names the version that served it, `1.0`.

| Status | When |
|---|---|
| 200 | Answered, perhaps with no cards |
| 400 | Wrong hook, missing context, bad feedback, or not JSON |
| 403 | A write from a page of another site |
| 404 | No such path, service or rule |
| 405 | No such method on this path |
| 406 | Another `Accepts-version` |
| 408 | Over 30 seconds |
| 412 | Prefetch data not supplied (`patient`, `observations` and `standing` for NEWS2), failed, or only part of an allergy list |
| 413, 415 | Body over 2 MiB; not `application/json` |
| 422 | JSON of the wrong shape, or data about another patient |
| 501 | Feedback sent where none is kept |

A refusal is `application/problem+json`. Every answer is `no-store` and carries
`x-request-id`. No CORS header is sent.
