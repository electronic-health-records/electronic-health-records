# Checking the audit trail every day (QA-3)

**NOT FOR CLINICAL USE.** No deployment runs this yet. It was tried on the development stack of
[tutorial 2](../../docs/tutorials/02-run-the-record/index.md) on 2026-12-12, with a row altered on purpose (below).

The audit trail is hash-chained with a keyed MAC, and `GET /api/audit/verify` recomputes the chain
([audit](../../spec/audit/index.md)). Nothing asks it on its own. [`scripts/audit-verify-check.sh`](../../scripts/audit-verify-check.sh)
asks it once, records the answer, and exits by what it found, so a scheduler can raise an alarm.

## What it needs

- `EHR_API`: the service's base address.
- `EHR_AUDIT_TOKEN_COMMAND`: a command that prints a bearer token whose holder has the `auditor` role. Each check is
  an access to the audit log and writes its own audit row in that holder's name, so use an identity kept for this job,
  not a person's. **Not tried:** a Keycloak service account (client credentials). The service checks that a token's
  `email` claim, when it has one, is verified; whether a service account's token is accepted, and with which role
  mapping, has to be tried before you rely on it. The integration tokens of the API cannot be used: they carry the
  `integrator` role only.
- `EHR_AUDIT_VERIFY_LOG`: the file the result is appended to, one line per run.
- `EHR_AUDIT_VERIFY_TIMEOUT` (optional, seconds, default 600): verification reads every row, so it grows with the
  trail.

The token goes to `curl` on its standard input, never on a command line. The log line holds the time, the HTTP status
and the answer, which has row counts, audit row ids and digests, and no patient data.

## Exit codes, and what to do

| Exit | Answer | Meaning | Do |
|---|---|---|---|
| 0 | 200 with `"intact": true` | The chain is intact | Nothing. Keep the `head` from the log line (below) |
| 1 | 409 | A row was altered, removed or added: `first_broken_id` and `reason` say where | A security incident: [incident response](../security/incident-response.md). Do not restore over the database; keep it as evidence. Rule out two mistakes first: a key [changed](#changing-the-key) without a new name, and "made without the key", which is also what rows from before a key was set say |
| 2 | 424 | Some rows could not be checked: their key is not held (`key-not-held`) | `causes` names the key. **If this site never used a key of that name, treat it as exit 1**: whoever can write to the database can write any name. Otherwise it is a key problem, not tampering: configure the missing key (`EHR_INTEGRITY_MAC_KEY`, or `EHR_INTEGRITY_MAC_KEYS_RETIRED` for an old one), then run again |
| 3 | anything else (a 200 that does not say intact included), or none | No verdict: no token, the service unreachable, a refusal (401, 403), or a failure (5xx) | Find out why the check could not run. An unchecked day is not a clean day |

Alert on every exit but 0. Two days of exit 3 in a row means the chain has gone unchecked for two days.

## Changing the key

Every row holds the name of the key that signed it. The first key is `k1` unless `EHR_INTEGRITY_MAC_KEY_ID` named it. To change it:

1. Run the check above, and keep its answer: it shows that the trail was sound under the old key.
2. Give the new key a new name, and keep the old one to check with:
   `EHR_INTEGRITY_MAC_KEY_FILE` (or `EHR_INTEGRITY_MAC_KEY`) is the new key, `EHR_INTEGRITY_MAC_KEY_ID=k2` its name, and
   `EHR_INTEGRITY_MAC_KEYS_RETIRED=k1:<the old key>`. Several former keys have commas between them.
3. Run `electronic-health-record check` with these settings. It refuses a former key that is not whole, and a name used twice.
4. Restart every replica together: one that still has the old settings cannot check what the others write.
5. Run the check again. It must answer 200.

Never take a former key away while rows that it signed are kept. **If the new key has no new name and the old one is not listed,
nothing can refuse it, and every earlier row is reported as altered** (exit 1): look here before you look for an intruder.
Until 2026-12-26 the name was read by nothing, so this procedure had that result however it was followed (FH-17).

**Not tried** on a running deployment. `EHR_INTEGRITY_MAC_KEYS_RETIRED` has no form that names a file, and `compose.yaml` and the
example deployment do not pass it or the name.

## Scheduling it

With systemd, a service and a timer (paths are examples):

```ini
# /etc/systemd/system/ehr-audit-verify.service
[Unit]
# OnFailure= names the unit that raises your alarm. It belongs here: under [Service], systemd ignores it.
OnFailure=ehr-alert@%n.service

[Service]
Type=oneshot
# Makes /var/log/ehr: a result that cannot be recorded is not a clean run (exit 3).
LogsDirectory=ehr
Environment=EHR_API=https://ehr.example
Environment=EHR_AUDIT_VERIFY_LOG=/var/log/ehr/audit-verify.log
Environment=EHR_AUDIT_TOKEN_COMMAND=/etc/ehr/auditor-token
ExecStart=/bin/sh /opt/ehr/scripts/audit-verify-check.sh

# /etc/systemd/system/ehr-audit-verify.timer
[Timer]
OnCalendar=*-*-* 02:30:00 UTC
Persistent=true

[Install]
WantedBy=timers.target
```

`ehr-alert@.service` is yours to write; none is supplied. Before relying on the alarm, run `systemd-analyze verify` on both
files, then make the check fail once on purpose (a wrong `EHR_AUDIT_TOKEN_COMMAND` gives exit 3) and see that the alarm
reaches a person. **Not tried here:** these units have not been run under systemd. Until 2026-12-23 this page had
`OnFailure=` under `[Service]`, where it does nothing: a unit copied from it before then raises no alarm.

With cron, `MAILTO` mails the error output of a failing run:

```text
30 2 * * * cd /opt/ehr && sh scripts/audit-verify-check.sh
```

## What a clean answer does not show

A keyed chain cannot be edited and recomputed without the key, but **removing the newest rows is not detected** unless
a `head` published earlier is given back as a checkpoint (`?checkpoint_id=…`, see the answer's `assurance`). Keep
the log where the database's owner cannot write, so its `head` values can serve as that checkpoint. This script does
not pass a checkpoint yet. A clean chain shows integrity, not that every access was logged (measure M-16 in
[clinical safety measures](../../spec/clinical-safety/measures.md)).

## The drill, 2026-12-12

On the tutorial 2 stack, with `dev.auditor` from tutorial 3:

1. The check answered 200 and exited 0.
2. As the database owner, the triggers on one partition were disabled, the `agent` of row 6 was changed, and the
   triggers enabled again (the append-only triggers stop anyone who cannot do that).
3. The check answered 409 (`"first_broken_id":6`, `"reason":"digest of row 6 does not match its content"`) and
   exited 1.

A run with no token (the environment not loaded) exited 3 and logged `none`. The 424 answer and an unreachable service
were tried only against the stub service of [`scripts/test_audit_verify_check.sh`](../../scripts/test_audit_verify_check.sh),
which runs in the `docs-backup-drill` gate.
