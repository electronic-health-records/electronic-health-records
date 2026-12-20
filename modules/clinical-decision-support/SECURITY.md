# Security policy

**Report a vulnerability privately**, never in a public issue: email **joel@joelparkerhenderson.com**, subject
`SECURITY: clinical-decision-support`. Say what you found, how to reproduce it, the commit, and what an attacker could do.
Describe personal data; never attach it.

| Stage | Target |
|---|---|
| Acknowledgement | 5 business days |
| Triage | 15 business days |
| Disclosure | With the fix, or 90 calendar days after the report |

There is one maintainer, so these are targets and not guarantees. A flaw that could show a wrong or missing message to a
clinician is treated as at least high severity. Good-faith research on your own installation is welcome; this cannot
authorise testing of someone else's.

## What the software does today

- **Callers are not authenticated.** So the service refuses to start on any address but loopback
  (`it_listens_on_this_machine_only`). Anyone who can run a program on the machine can call it.
- It never calls out: `fhirServer` and `fhirAuthorization` in a request are ignored and not logged.
- Logs hold the service, the hook instance, the card ids and the status, and nothing about the patient.
- Feedback comments are dropped, because they may name a patient.
- A write from a page of another site is refused, and no CORS header is sent.
- Bodies are limited to 2 MiB; answers are `no-store`. Text from a request is escaped before it enters Markdown.
- The UI has a strict content security policy, and only its server reaches the service.

Not built: authentication and JWT checks (SE-1), TLS (SE-2), audit (AU-1), rate limits (SE-3). Nobody has audited it.
