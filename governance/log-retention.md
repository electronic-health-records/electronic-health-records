# Log retention (DRAFT, unreviewed)

The service's own log lines are one JSON object each in production, with a request id that joins them to the audit trail, the route's template and no query string (QI-50, service spec "Request id in the audit trail"). What a log line may still hold is in the table below.

**No period on this page has been reviewed by anyone.** It is a starting point for the deploying organisation, which runs the logs and sets the periods with its records manager, information security lead and data protection officer. The record's own retention is in the [retention schedule](retention-schedule.md). QI-56, 2026-12-12.

This page separates the **audit trail**, which is part of the record and kept with it, from **operational logs**, which help run and repair the service and should be short-lived and free of personal data.

## What is logged, where, and what it holds

| Log | Where | Personal data | Kept by | Draft period (UNREVIEWED) |
| --- | --- | --- | --- | --- |
| **Audit trail** | `audit_events` in the database, hash-chained, append-only; older months move to `audit_archive` | Yes: the user, the patient's record, the client's IP address | The service | **As long as the record it describes**, so as long as the longest record. England's Records Management Code keeps an electronic patient record system's audit trails for "the retention period of the last entry" ([retention schedule](retention-schedule.md), class `audit`). Never deleted by the service |
| **Break-glass grants and reviews** | `break_glass_grants`, `break_glass_reviews` | Yes | The service | As the audit trail |
| **Refused HL7 messages** | `feed_refusals` with the raw message | Yes: the message holds identity | The service | As the `feed` class in the retention schedule (a draft by analogy) |
| **The service's log** | `tracing` lines on standard output, collected by the deployment | **Should hold none.** `tests/http_log_privacy.rs` registers, reads, changes and refuses a marked patient and finds no marker and no record id in any line at any level; `tests/mllp_feed.rs` does the same for HL7 values (IH-4) | The deployment's log store | **90 days** (an engineer's figure: long enough to look into a fault reported weeks late; anything longer-lived belongs in the audit trail) |
| **Metrics** | `/metrics`, scraped by the deployment | None: labels are the method, the route template (`/api/patients/{id}`, not the id) and the status | The deployment's metrics store | 13 months (an engineer's figure: a year compared with the one before) |
| **The UI server's log** | Node's standard error | None by design: two lines, both about the session store failing, with the error's message | The deployment's log store | As the service's log |
| **A reverse proxy's or load balancer's access log** | The deployment's proxy | **Yes.** A URL holds a patient record's id (`/api/patients/…`, `/patients/…`), so an access log ties a client address and a time to a patient's record. None is shipped; every real deployment has one | The deployment | As short as the deployment can manage, **or switch off the path in it**; treat as personal data. Its access must be as narrow as the audit trail's |
| **PostgreSQL's server log** | The database server | **Can hold values.** Statements reach the server with bound parameters, so their text holds none; but an error's `DETAIL` line can (a unique or check constraint names the values that broke it) | The deployment | As the service's log; restrict who reads it |
| **Keycloak's events** | Keycloak | Sign-ins by user | The deployment | Off in the development realm (`operations/keycloak/epr-realm.json` turns no events on). If a deployment turns them on, they hold staff identities and need their own period |
| **The audit chain check's log** | `scripts/audit-verify-check.sh` appends one line per run | None expected: the time, the HTTP status and the service's answer, which describes the chain (not checked field by field) | The deployment | 13 months, as metrics |

## Rules (proposed)

1. **The audit trail is the durable record of who did what.** No operational log is kept longer to make up for it, and none is used as evidence of access in its place.
2. **An operational log holds no personal data.** The tests above hold the service to that for the routes they call. Anything that cannot meet it (a proxy's access log, the database server's log) is treated as personal data, kept shortest, and read by fewest.
3. **Periods are set by the deployment and written down** in its own copy of this page, with who agreed them and when.
4. **Deletion at the end of a period is the log store's job**, not the service's. The service deletes nothing but its own 24-hour idempotency answers.
5. **A log needed for an incident, a complaint, an access request or legal proceedings is held** past its period until that ends; the log store must be able to hold one log or one period.

## Not done, not verified

- No figure here has a source except the audit trail's; 90 days and 13 months are an engineer's draft. No records manager, security lead or data protection officer has seen them.
- The service's log was checked for personal data only by the two tests named, which say what they do not cover: background tasks on other threads, lines written only on a database or identity-provider failure, routes they do not call, and a proxy's access log.
- No log store, rotation or deletion is configured in this repository, and none was tried.
- An EU deployer's national rules on log retention were not read.
