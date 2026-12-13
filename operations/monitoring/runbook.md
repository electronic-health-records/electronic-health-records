# Monitoring runbook: what to do when an alert fires

**NOT FOR CLINICAL USE. A first draft by the project, not an operating procedure.** Each alert in
[`alerts.yml`](alerts.yml) has a section here under its exact name; a service test (`tests/alert_rules.rs`) fails when one
is missing. Who is woken, how fast and by what is the deployer's ([README](README.md), "Not done"). The steps say what to
look at first and what to tell clinical staff; they were written from the code, not from an incident, and no operations
lead has reviewed them.

For any alert that leaves clinicians without information they rely on, tell the ward or the service desk **what is out of
date and since when**, in plain words, before fixing it. A missing record that looks complete is worse than an outage.

## EprAuditAppendFailing

**Critical.** An audit row was not written, so an access may be unrecorded.

1. Read the service log for the failure: the database refused the write, the connection pool was exhausted, or the
   disk is full.
2. Run the chain check (`GET /api/audit/verify`, auditor role, or `scripts/audit-verify-check.sh`). A broken chain is a
   security incident: follow [incident response](../security/incident-response.md).
3. Do not restart in a loop: a write and its audit row are one transaction, so a failed audit write also refused the
   clinical write; staff will have seen an error and may retry.
4. Tell the Clinical Safety Officer and the information governance lead: accesses during the gap may need to be
   reconstructed from other logs.

## EprUnauditedRefusals

**Warning.** Requests were refused before they could be audited: an authentication failure, or the service was
unavailable.

1. If it coincides with a Keycloak problem, check the identity provider first. A clock difference makes valid tokens
   look expired (AGENTS.md, "The Podman VM's clock drifts").
2. If many come from one address, see EprLockoutsRising.
3. Nothing is lost from the record: these requests did nothing. The alert exists because an unaudited refusal is also an
   unaudited attempt.

## EprFeedCritical

**Critical.** An HL7 feed judged itself critical: messages may have stopped (`EPR_FEED_SILENCE_MINUTES`), or refusals are
waiting (`EPR_FEED_REFUSALS_CRITICAL`).

1. `GET /api/feed/health` says which, per sender.
2. Silence: ask the sending system's team whether they are sending. Do not assume quiet hours.
3. Refusals: work the queue at `/admin/feed` (see EprFeedRefusals).
4. Tell staff that patient details from that sender (addresses, admissions, transfers) **may be out of date since the
   last message**. [HL7 going live](../hl7/going-live.md) says when to go back rather than fix forward.

## EprFeedWarning

**Warning, held 15 minutes.** Same causes as EprFeedCritical, below its threshold. Look at `/api/feed/health` and the
queue before it becomes critical.

## EprFeedHealthUnknown

**Warning, held 30 minutes.** The service has nothing to judge the feed by: no message since it started, or the feed is
configured but not connected. Unknown is not healthy. Check the listener is up and the sender is pointed at it
([HL7 setup](../hl7/README.md)).

## EprFeedRefusals

**Warning.** Messages were refused. Each waits at `/admin/feed` for a person, and the change it carried is **not in the
record** until then.

1. Open `/admin/feed`; each refusal shows why.
2. A new kind of refusal after a change on either side is a stop signal ([HL7 going live](../hl7/going-live.md)).
3. Resolve each one; never resend a batch blindly, since order matters for patient details.

## EprOutboxStuck

**Warning.** Events failed delivery `MAX_ATTEMPTS` (5) times and are left; another system has not received them and
will not without a person.

1. The service log names the sink and its error.
2. List them with the read-only data check [`outbox-stuck.sql`](../data-checks/outbox-stuck.sql): each event's topic, key,
   age, failed attempts and last reason, with no payload. There is **no screen or route** yet, and releasing one for
   another try (`axa::outbox::release`, audited with who and why) has no route either: ask the service team. This is
   a gap, not a procedure.
3. Tell the receiving system's team which events they are missing.

## EprOutboxBacklog

**Warning, held 15 minutes.** Over 100 events are waiting. The receiving system is slow or down, or the relay is not
running (`EPR_OUTBOX_INTERVAL_SECS`). Check the receiver first; the backlog drains by itself once it answers.

## EprRateLimiterOverflowed

**Warning.** The limiter's table was full, so some requests were let through uncounted and limits
(`EPR_RATE_LIMIT_PER_MINUTE`) were not enforced for them. Usually many distinct client addresses at once: a load test, a
misconfigured proxy that hides the real address, or an attack. Check the proxy's `X-Forwarded-For` handling first.

## EprLockoutsRising

**Info.** Over 20 requests in 15 minutes came from locked-out addresses (`LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT`). Possible
password guessing, or one client with a stale credential retrying. If it is one internal address, find the client; if
it is many outside ones, treat it as an attack ([incident response](../security/incident-response.md)).

## EprSlowRequests

**Warning, held 10 minutes.** The slowest 5 percent of requests take over 2 seconds. SAFER calls this a functional
downtime: staff may give up and work around the system.

1. The histogram `epr_http_request_duration_seconds` is labelled by method, route template and status: find the slow
   routes with `histogram_quantile(0.95, sum by (le, route) (rate(epr_http_request_duration_seconds_bucket[5m])))`.
2. One slow route usually means a database query; all routes slow usually means the database or the host.
3. If it lasts, tell staff which screens are slow, so they know it is not their own computer.
4. A slowdown that follows a release is a reason to go back ([bad release](../release/bad-release.md)).

## After any outage over 24 hours

SAFER Contingency Planning 3.3 asks for an in-depth review (root cause, or failure modes and effects). No review procedure
exists here yet; until one does, record the timeline, what staff could not see, and what was changed, beside the
incident response record.
