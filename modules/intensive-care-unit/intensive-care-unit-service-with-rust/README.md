# intensive-care-unit (service)

Axum and `axa` service over [the scores crate](../intensive-care-unit-scores-with-rust/README.md): SOFA, CAM-ICU, the ICU Liberation bundle and validated flowsheet readings, as JSON. **NOT FOR CLINICAL USE.**

It stores nothing and logs nothing about a patient: every answer is computed from the request. There is no sign-in, so it listens on this machine only (`ICU_BIND`, default `127.0.0.1:1261`; a non-loopback address is refused).

| Route | Does |
|---|---|
| `GET /api/site` | The site's Clinical Safety Officer (`ICU_CLINICAL_SAFETY_OFFICER`) or null |
| `GET /api/tables` | Which SOFA table the answers follow, and what is not built |
| `POST /api/sofa` | Score the organ systems. Unknown fields, including extra keys in `vasopressors`, return 422. A total is still possible without urine output (AD-25, awaiting clinical review) |
| `POST /api/cam-icu` | Screen for delirium; RASS -4 and -5 are `"Unassessable"`, never negative |
| `POST /api/bundle` | Count one day of the ICU Liberation bundle; a blank, or a blank reason, is unrecorded |
| `POST /api/flowsheet/charted` | The charted value for each hour: only validated readings, at most 10,000 a request |
| `GET /_health/live`, `/_health/ready` | Liveness and readiness |

The API is versioned by the `Accepts-version` header, never by the path. Every answer is `Cache-Control: no-store`.

```sh
cargo run                      # listens on 127.0.0.1:1261
cargo fmt --all --check && cargo clippy --all-targets -- -D warnings && cargo test
```
