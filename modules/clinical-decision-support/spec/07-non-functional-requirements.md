## 7. Non-Functional Requirements

| ID | Requirement | State |
|---|---|---|
| NFR-1 | An answer within 500 ms at the 95th percentile, client to client | not measured (OP-1) |
| NFR-2 | No panic on any input | held by lints; no fuzzing (EN-2) |
| NFR-3 | Callers are authenticated | not built (SE-1); loopback only until then |
| NFR-4 | No patient detail in a log, a refusal or the feedback file | built; partly tested |
| NFR-5 | WCAG 2.2 AA | axe passes; no manual test |
| NFR-6 | Words in locale tables | English only, in one file (UI-1) |
| NFR-7 | When the service fails, the client's work goes on and the gap is shown | the client's part |
