# Revenue cycle management service: specification

Crate `revenue-cycle-management-service`, version 0.1.0, 2026-12-20, not published. Axum and `axa` over the
[library](../../revenue-cycle-management/spec/index.md), which decides every rule. The [UI](../../revenue-cycle-management-ui-with-svelte/spec/index.md) is its one client.

## Boundary

Billing stays out of scope for version 1.0 of the electronic health record ([scope](../../../../spec/02-scope.md)). The record's service and
this one do not call each other, and neither depends on the other's code.

## Rules

| Id | Rule | Test (in `tests/api.rs`) |
|---|---|---|
| RCS-1 | It is stateless. The caller sends the claim and keeps what comes back; nothing is stored. | `a_claim_goes_from_check_to_payment_with_nothing_kept_between` |
| RCS-2 | It has no sign-in, so it refuses to start in an environment `axa` holds to production rules. | `it_does_not_start_in_production` |
| RCS-3 | A refusal is an RFC 9457 problem, 422, with a `code`: `invalid`, `out_of_range`, `currency_mismatch` or `transition`. | `a_refusal_is_a_problem_with_a_code` |
| RCS-4 | A problem names a field and a reason, never what was in the field. A field that should not be there is refused. | `a_body_the_library_would_not_build_is_refused_without_quoting_it` |
| RCS-5 | Only a check makes a claim ready; `next` lists the steps `advance` would take and never lists `ready`. | `unknown_eligibility_leaves_a_claim_a_draft_and_says_why` |
| RCS-6 | What cannot be worked out is `null`, never zero. | `the_calculations_answer` |
| RCS-7 | Outside production it listens on 127.0.0.1 unless `BINDING` says otherwise. | the UI's browser tests, which call that address |
| RCS-8 | A claim line may carry the `patient` of the charge it came from (`activity.patient` in `/api/captures`); 422 when that is not the claim's patient. A line without one is not checked, so a caller that builds lines from charges must send it. | `a_line_for_another_patient_is_refused_without_naming_them` |

`axa` refuses a `POST` whose `Origin` is another site (403), so a browser page elsewhere cannot call it.

## Endpoints

Each takes and returns JSON. No path has a version ([API surface](../../../../spec/09-api-surface.md)); `Accepts-version` is not read, as there is one version.

| `POST` | Takes | Answers |
|---|---|---|
| `/api/captures` | `activities`, `price_list` | `charges`, and `uncaptured` with reasons |
| `/api/claims/check` | `claim` (a draft), `coverage`, `on`; optional `rules`, `authorizations` | `status`, `next`, `total`, `claim`, `clean`, `report` |
| `/api/claims/advance` | `claim`, `to`, `on`; optional `reason` | `status`, `next`, `total`, `claim` |
| `/api/accounts` | `claim`; optional `remittances`, `takebacks`, `patient_payments`, `patient_refunds`, `expected` | `lines` (each with its takebacks, their days and reasons), `outstanding`, `patient_balance`, `overpaid`, `denied`, `review`. A takeback dated before the first remittance is a `422` |
| `/api/receivables/age` | `receivables`, `currency`, `on` | the balance in each band, and credits |
| `/api/measures` | `accepted_first_time`, `sent`, `owed`, `charged`, `period_days` | `clean_claim_rate` (hundredths of one per cent), `days_in_receivables` (tenths of a day) |
| `/api/payment-plans` | `balance`, `count`, `first_due` | `instalments` |

`GET /_health/live`, `/_health/ready` and `/_health/startup` are `axa`'s.

## Not built

Sign-in, roles, audit, storage, a rate limit of its own, an OpenAPI document, metrics, a container image. Because the caller holds
the claim, the service cannot tell a claim it made from one the caller wrote: the library replays the history, which
refuses an impossible one, not an invented one. Storage and sign-in have to come together (RV-7).
