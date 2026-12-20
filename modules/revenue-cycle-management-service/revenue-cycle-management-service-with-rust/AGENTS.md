# AGENTS.md — Revenue cycle management service

Axum and `axa`, no database. Read [`spec/index.md`](spec/index.md) first.

- **No rules here.** A billing rule, figure or check belongs in the [library](../../revenue-cycle-management/AGENTS.md).
- **Stateless, with no sign-in.** Do not add storage without sign-in and audit, and keep the refusal to start in production until then.
- **Separate from the record.** Do not call the electronic health record's service or its database (OQ-PP4).
- Use `axa::extract::Json`, not Axum's: its errors quote nothing the caller sent.
- `axa-test` brings `axum-test`; do not add a second one.
- Gates: `scripts/gates/rcm-service-*.sh`, or `EHR_CI_ONLY=rcm sh scripts/ci-local.sh --fast`.
