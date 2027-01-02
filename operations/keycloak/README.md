# Keycloak

The API accepts two kinds of bearer token: a PASETO (`v4.…`) from the authentication service, and an access token
from a **Keycloak** realm. This page says how to run Keycloak under Podman for development, point the API at it, and
what is and is not built. **Development only**: a production Keycloak sits behind TLS and is not set up here. One behind TLS,
with a second factor and its console shut in, is in the [example deployment](../example-deployment/README.md).

## What the API checks

When `EHR_KEYCLOAK_URL` is set, any bearer token that does not start `v4.` is offered to Keycloak:

- its signature, against the realm's published keys (discovery and key refresh are automatic);
- its issuer must be exactly `{EHR_KEYCLOAK_URL}/realms/{EHR_KEYCLOAK_REALM}`;
- its `aud` must contain one of `EHR_KEYCLOAK_AUDIENCES` (the realm's audience mapper adds `ehr-api`);
- it must not be expired, and an `email` claim must have `email_verified: true`
  (`EHR_KEYCLOAK_REQUIRE_VERIFIED_EMAIL=false` turns that check off).

The caller's identity is the token's `sub`, which the audit trail records. A `v4.` token is never offered to Keycloak
and a Keycloak token is never offered to the PASETO verifier.

The service **refuses to start** if the Keycloak configuration is half-done: no realm, no audience, an `http://` URL
that is not loopback, or a malformed role map. The URL must be `https` except for `127.0.0.1`/`localhost`.

| Variable | Meaning |
|---|---|
| `EHR_KEYCLOAK_URL` | Server base URL, no `/realms/…`. Unset = Keycloak off |
| `EHR_KEYCLOAK_REALM` | Realm name (`ehr` in the development realm) |
| `EHR_KEYCLOAK_AUDIENCES` | Comma-separated accepted `aud` values (`ehr-api`) |
| `EHR_KEYCLOAK_ROLE_MAP` / `_ROLE_MAP_FILE` | JSON role → attributes map, consulted by the route and record-level authorization gates |
| `EHR_KEYCLOAK_REQUIRE_VERIFIED_EMAIL` | `false`/`0`/`no`/`off` to disable the email check |
| `EHR_SECOND_FACTOR` | What a token must say about a second factor, such as `amr=otp` or `amr=otp,amr=hwk`. Unset = not asked ([below](#asking-for-a-second-factor)) |

### Asking for a second factor

Keycloak says nothing in a token about how a person signed in until the realm is told to. In the `auth-otp-form` step's settings, give an
authenticator reference (`default.reference.value`: `otp`, and `default.reference.maxAge`: as long as a session may last), and add the
"Authentication Method Reference (AMR)" mapper (`oidc-amr-mapper`) to the client, for the access token.
[realm.py](../example-deployment/realm.py) does both. Then set `EHR_SECOND_FACTOR=amr=otp`. Tried with Keycloak 26.8.3 on 2026-12-26: the
word stays in the token when it is refreshed and when the person comes back with the sign-in cookie, and is absent when the step is taken out.

- Do the realm first. With the setting on and a realm that says nothing, **every person is refused**.
- The sign-in at which a person sets up their device asks for no code, so it is refused; the next one is not.
- `acr=2` asks for that exact level instead. It is the weaker witness: a level is a number beside a step in the realm, and stays when the step goes.
- Integration tokens (`ehr_…`) are not asked. A Keycloak service account and a PASETO are, and cannot say it: they are refused.
- The development realm sets none of this.

## Run it (Podman)

```sh
export POSTGRES_PASSWORD=devpw KEYCLOAK_ADMIN_PASSWORD=adminpw      # throwaway values
podman compose --profile keycloak up -d --wait postgres keycloak   # http://127.0.0.1:8081
```

Keycloak keeps its state in the `keycloak` database on the compose PostgreSQL (created by `ci/postgres-init/10-keycloak.sql`
on a **fresh** volume; on an existing volume run
`podman compose exec postgres psql -U ehr -d electronic_health_record -c 'CREATE DATABASE keycloak'`). It imports the
realm `ehr` from [`ehr-realm.json`](ehr-realm.json): clients `ehr-api` (the resource server), `ehr-web` (the UI, code
flow with PKCE), and `ehr-dev-cli` (**development only**, password grant for scripts), each adding `ehr-api` to the
token's audience; a realm role for each role in [`role-map.json`](role-map.json), under the same name. Admin console:
http://127.0.0.1:8081 as `admin` with `KEYCLOAK_ADMIN_PASSWORD` (default: the PostgreSQL password).

## Sign in to the UI

The UI's `ehr-web` client signs readers in (task SE-9). Start the API as below, then the UI on a port the client allows (3000, 4310 or
5173 on `127.0.0.1` or `localhost`; see `ehr-realm.json`):

```sh
cd electronic-health-record-ui-with-svelte && pnpm run build
EHR_ENVIRONMENT=local EHR_ALLOW_INSECURE_COOKIE=1 EHR_API_URL=http://127.0.0.1:1241 EHR_OIDC_ISSUER=http://127.0.0.1:8081/realms/ehr EHR_PUBLIC_URL=http://127.0.0.1:4310 \
  pnpm exec vite preview --host 127.0.0.1 --port 4310 --strictPort
# end-to-end, with the dev user from below: EHR_E2E_API_URL=… EHR_E2E_PASSWORD=$DEV_USER_PASSWORD \
#   pnpm exec playwright test -c playwright.keycloak.config.ts
```

Use `127.0.0.1` for both the UI and Keycloak, and pass `--binding 127.0.0.1` to the API if `localhost` resolves to `::1` here.

No user is committed. Make one, then get a token:

```sh
export DEV_USER_PASSWORD=throwaway-pw
sh scripts/keycloak-dev-user.sh dev.clinician clinician   # verified email, realm role clinician (omit the role for none: the API answers 403)
sh scripts/keycloak-dev-token.sh                # prints an access token
```

The whole of this page as one command, with sample patients: `sh scripts/try-it.sh up`
([tutorial](../../docs/tutorials/02-run-the-record/index.md)). The sign-in browser tests against that stack, with the
users they need: `sh scripts/try-it-browser.sh`; the gate `scripts/gates/try-it.sh` does both, nightly in CI.

Run the API on the **host** against it (the API refuses a plain-HTTP Keycloak URL that is not loopback, so it cannot reach
`http://keycloak:8080` from inside compose). `compose.yaml` publishes no database port; for a host-run API add
`-f compose.yaml -f compose.dev.yaml` to the `podman compose` command above, which publishes PostgreSQL on
`127.0.0.1:${EHR_DEV_PG_PORT:-5432}` (development only), and use
`DB_URL=postgres://ehr:$POSTGRES_PASSWORD@127.0.0.1:5432/electronic_health_record`:

```sh
EHR_REQUIRE_AUTH=true EHR_KEYCLOAK_URL=http://127.0.0.1:8081 EHR_KEYCLOAK_REALM=ehr EHR_KEYCLOAK_AUDIENCES=ehr-api \
  EHR_KEYCLOAK_ROLE_MAP_FILE=$PWD/operations/keycloak/role-map.json DB_URL=… cargo run -- start --binding 127.0.0.1
curl -X POST http://127.0.0.1:1241/api/patients/compare -H "authorization: Bearer $(sh scripts/keycloak-dev-token.sh)" \
  -H 'content-type: application/json' -d '{"a":{},"b":{}}'
```

## Standalone PostgreSQL and Redis (no compose)

```sh
EHR_PG_PASSWORD=devpw sh scripts/podman-postgres.sh up        # PostgreSQL 19 on 127.0.0.1:5432, named volume
EHR_REDIS_PASSWORD=devpw sh scripts/podman-redis.sh up        # Redis 7 on 127.0.0.1:6379, no volume
sh scripts/podman-postgres.sh url; sh scripts/podman-redis.sh url
```

Ports, names and the database are set by `EHR_PG_*` and `EHR_REDIS_*` (see the scripts' headers); both bind to loopback only.
`down` removes the container; `destroy` (PostgreSQL) also deletes its data.

## What is not built

- **Roles gate routes and record-level policy.** With `EHR_KEYCLOAK_ROLE_MAP_FILE=operations/keycloak/role-map.json`, a realm role named
  like a policy role (`clinician`, `nurse`, …) becomes the token attribute `role=<name>`, and the API's route and record-level gates (SE-1 to SE-4: care relationships, consent, break-the-glass, and label masking) check it. A
  valid token with no mapped role is authenticated but gets 403 everywhere; **without the role-map variable every Keycloak user gets
  403**.
- **Organisation is a role.** The audit trail and the patient's access log (SE-6) record the caller's roles and organisations. With
  Keycloak, an organisation is a realm role that `role-map.json` maps to `{"organisation": ["riverside"]}` (the development realm has
  `org-riverside`; `keycloak-dev-user.sh dev.clinician clinician,org-riverside` gives both). It grants nothing by itself. Only short
  lowercase tokens are kept.
- **UI sign-in is limited.** The UI signs in through `ehr-web` (SE-9); sessions stay in process memory unless `EHR_SESSION_REDIS_URL` and `EHR_SESSION_ENCRYPTION_KEY` are configured, the UI does not react to Keycloak-initiated back-channel logout, and its Keycloak end-to-end run is not in CI.
- **Not tested against a Keycloak that has been upgraded, clustered, put behind TLS or brokered to Entra ID.** The development
  realm was exercised only on Keycloak 26.3.0, `start-dev`, one node.
- Production hardening of Keycloak itself (TLS, hostname, secrets, backups, realm export policy) is a deployer's job.
