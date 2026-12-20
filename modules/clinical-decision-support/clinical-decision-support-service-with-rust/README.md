# clinical-decision-support-service

CDS Hooks 2.0 over the [engine](../clinical-decision-support-engine-with-rust/README.md). Not for clinical use.

```sh
cargo run    # 127.0.0.1:1251
cargo test   # needs nothing running
```

| Setting | Meaning | Default |
|---|---|---|
| `CDS_BIND` | Address and port. Loopback only: anything else stops the start | `127.0.0.1:1251` |
| `CDS_CLINICAL_SAFETY_OFFICER` | The name of this site's Clinical Safety Officer, shown in the UI. It accepts no hazard | unset: the UI says none is named |
| `CDS_FEEDBACK_FILE` | Where feedback is appended, one JSON object a line | unset: feedback is answered 501 |

Routes: [API surface](../spec/09-api-surface.md). Internals: [spec/index.md](spec/index.md).
