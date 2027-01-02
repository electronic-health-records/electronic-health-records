# Monitoring runbook: what to do when an alert fires

**NOT FOR CLINICAL USE. A first draft by the project, not an operating procedure.** Each alert in
[`alerts.yml`](alerts.yml) has a section here under its exact name; a service test (`tests/alert_rules.rs`) fails when one
is missing. Who is woken, how fast and by what is the deployer's ([README](README.md), "Not done"). The steps say what to
look at first and what to tell clinical staff; they were written from the code, not from an incident, and no operations
lead has reviewed them.

For any alert that leaves clinicians without information they rely on, tell the ward or the service desk **what is out of
date and since when**, in plain words, before fixing it. A missing record that looks complete is worse than an outage.

## EhrDown

**Critical, held 2 minutes.** The service does not answer the monitor. Every other alert about it is silent meanwhile, and
one that was firing, such as a critical feed, has cleared without being fixed.

1. Try the service from the monitor's network: `/_health/live`, then `/_health/ready`. If it answers, the fault is between them, or
   `EHR_METRICS` is not on (`GET /metrics` is then a 404).
2. If it does not, read why the container stopped, and the log's last lines. Check the database and the disk.
3. Tell the ward or the service desk that the record is not available and since when, and start the
   [downtime procedure](../downtime/README.md).
4. When it is back, look at the feed and the outbox: messages may have waited, or been refused.

## EhrNotScraped

**Critical, held 5 minutes.** Prometheus has no target with the job name `ehr`, so none of these alerts can fire.

1. Look at the monitor's own target list. The job may have been renamed or removed, or its service discovery finds nothing.
2. Until it is back, nobody is told of a fault: say who looks at the service by hand.

## EhrServerErrors

**Critical, held 5 minutes.** More than 5 percent of requests were answered with a server error (a status of 500 or more).

1. Find where: `sum by (route, status) (rate(ehr_http_request_duration_seconds_count{status=~"5.."}[5m]))`.
2. 503 on every route usually means the database. 500 on one route is usually a fault in it: read the log.
3. Tell staff that what they typed may not have been saved, and to check it. A write that failed stored nothing.
4. If it began with a release, go back ([bad release](../release/bad-release.md)).

## EhrAuditAppendFailing

**Critical.** An audit row was not written, so an access may be unrecorded.

1. Read the service log for the failure: the database refused the write, the connection pool was exhausted, or the
   disk is full.
2. Run the chain check (`GET /api/audit/verify`, auditor role, or `scripts/audit-verify-check.sh`). A broken chain is a
   security incident: follow [incident response](../security/incident-response.md).
3. Do not restart in a loop: a write and its audit row are one transaction, so a failed audit write also refused the
   clinical write; staff will have seen an error and may retry.
4. Tell the Clinical Safety Officer and the information governance lead: accesses during the gap may need to be
   reconstructed from other logs.

## EhrUnauditedRefusals

**Warning.** Requests were refused before they could be audited: an authentication failure, or the service was
unavailable.

1. If it coincides with a Keycloak problem, check the identity provider first. A clock difference makes valid tokens
   look expired (AGENTS.md, "The Podman VM's clock drifts").
2. If many come from one address, see EhrLockoutsRising.
3. Nothing is lost from the record: these requests did nothing. The alert exists because an unaudited refusal is also an
   unaudited attempt.

## EhrFeedCritical

**Critical.** An HL7 feed judged itself critical: messages may have stopped (`EHR_FEED_SILENCE_MINUTES`), or refusals are
waiting (`EHR_FEED_REFUSALS_CRITICAL`).

1. `GET /api/feed/health` says which, per sender.
2. Silence: ask the sending system's team whether they are sending. Do not assume quiet hours.
3. Refusals: work the queue at `/admin/feed` (see EhrFeedRefusals).
4. Tell staff that patient details from that sender (addresses, admissions, transfers) **may be out of date since the
   last message**. [HL7 going live](../hl7/going-live.md) says when to go back rather than fix forward.

## EhrFeedWarning

**Warning, held 15 minutes.** Same causes as EhrFeedCritical, below its threshold. Look at `/api/feed/health` and the
queue before it becomes critical.

## EhrFeedHealthUnknown

**Warning, held 30 minutes.** The service has nothing to judge the feed by: no message since it started, or the feed is
configured but not connected. Unknown is not healthy. Check the listener is up and the sender is pointed at it
([HL7 setup](../hl7/README.md)).

## EhrFeedRefusals

**Warning.** Messages were refused. Each waits at `/admin/feed` for a person, and the change it carried is **not in the
record** until then. The alert clears 15 minutes after the last refusal, **not** when the queue is empty.

1. Open `/admin/feed`; each refusal shows why.
2. A new kind of refusal after a change on either side is a stop signal ([HL7 going live](../hl7/going-live.md)).
3. Resolve each one; never resend a batch blindly, since order matters for patient details.

## EhrOutboxStuck

**Warning.** Events failed delivery `MAX_ATTEMPTS` (5) times and are left; another system has not received them and
will not without a person.

1. The service log names the sink and its error.
2. List them with the read-only data check [`outbox-stuck.sql`](../data-checks/outbox-stuck.sql): each event's topic, key,
   age, failed attempts and last reason, with no payload. There is **no screen or route** yet, and releasing one for
   another try (`axa::outbox::release`, audited with who and why) has no route either: ask the service team. This is
   a gap, not a procedure.
3. Tell the receiving system's team which events they are missing.

## EhrOutboxBacklog

**Warning, held 15 minutes.** Over 100 events are waiting. The receiving system is slow or down. Check the receiver
first; the backlog drains by itself once it answers. This alert says nothing when the relay is off
(`EHR_OUTBOX_INTERVAL_SECS` unset): the count is then not read, the gauge has no value, and no alert fires.

## EhrNoSignInKeys

**Critical, held 5 minutes.** The service holds no usable PASETO key, so everyone who signs in that way is refused with a
401. Sign-in through Keycloak and integration tokens are not affected.

1. The service log gives the reason ("PASETO key set fetch failed").
2. Open the address in `EHR_PASETO_KEYS_URL` from the service's network: it must answer 200 over https with at least one
   Ed25519 key. Tell the authentication service's team if it does not.
3. **No restart is needed.** The service asks again at least every 5 minutes, and sooner after a first failure.
4. Tell staff to use the downtime procedure until sign-in works.

## EhrSignInKeyFetchFailing

**Warning, held 15 minutes.** The key set could not be fetched, or held no usable key. The keys held stay in use, so people
can still sign in. **If a key was withdrawn because it was stolen, it is still accepted.** Restart the service only then,
and know that nobody can sign in with a PASETO until the key set can be fetched again.

## EhrRateLimiterOverflowed

**Warning.** The limiter's table was full, so some requests were let through uncounted and limits
(`EHR_RATE_LIMIT_PER_MINUTE`) were not enforced for them. Usually many distinct client addresses at once: a load test, a
misconfigured proxy that hides the real address, or an attack. Check the proxy's `X-Forwarded-For` handling first.

## EhrLockoutsRising

**Info.** Over 20 requests in 15 minutes came from locked-out addresses (`LOCKOUT_CLIENT_ADDRESS_AFTER_COUNT`). Possible
password guessing, or one client with a stale credential retrying. If it is one internal address, find the client; if
it is many outside ones, treat it as an attack ([incident response](../security/incident-response.md)).

## EhrSlowRequests

**Warning, held 10 minutes.** The slowest 5 percent of requests take over 2 seconds. SAFER calls this a functional
downtime: staff may give up and work around the system.

1. The histogram `ehr_http_request_duration_seconds` is labelled by method, route template and status: find the slow
   routes with `histogram_quantile(0.95, sum by (le, route) (rate(ehr_http_request_duration_seconds_bucket[5m])))`.
2. One slow route usually means a database query; all routes slow usually means the database or the host.
3. If it lasts, tell staff which screens are slow, so they know it is not their own computer.
4. A slowdown that follows a release is a reason to go back ([bad release](../release/bad-release.md)).

## After any outage over 24 hours

SAFER Contingency Planning 3.3 asks for an in-depth review (root cause, or failure modes and effects). The draft
[downtime procedure](../downtime/README.md) says what to record and the recovery order; no review form exists yet.
