# An example deployment

**NOT FOR CLINICAL USE. Never enter real patient data.** This runs the whole record on one machine, as a deployment should be
put together and [compose.yaml](../../compose.yaml) is not: private networks, TLS 1.3, a second factor for everybody, secrets in files, and
copies that only an offline key opens. A script then tries each of those claims. It is an example to read and to argue with, not a
hosting design: [what it does not do](#what-it-does-not-do) is as much of it as what it does.

```sh
sh operations/example-deployment/example.sh up                          # the first build takes many minutes
sh operations/example-deployment/example.sh add-user a.nurse nurse      # prints a first password
sh operations/example-deployment/example.sh check                       # tries what this page claims
sh operations/example-deployment/example.sh destroy                     # stops it, and deletes its data and secrets
```

It needs Podman with a compose provider, openssl and python3, and it listens on `127.0.0.1:8443` only. The names it uses,
`record.example.test` and `sign-in.example.test`, are in no DNS: `up` prints the line for your hosts file. The settings are at the top
of [example.sh](example.sh).

## How it is put together

| Service | Can be reached by | Reaches |
|---|---|---|
| `edge` (Caddy): the only open port, TLS 1.3 only | This machine | The screens, the sign-in service, and the API's network |
| `ui`: the screens and their server | The edge | The API, the session store, the edge (to sign in) |
| `api`: the record's service | The screens. **It has no address outside** | The clinical database, the edge (for the sign-in service's keys) |
| `clinical-db` (PostgreSQL) | The API, the migration, the backup | Nothing |
| `identity` (Keycloak) | The edge, which lets out only what a sign-in needs: no administration console | Its own database |
| `identity-db` (PostgreSQL) | Keycloak | Nothing |
| `session-store` (Redis) | The screens | Nothing |

Every network but the edge's is internal: nothing on one reaches the internet. Staff accounts and patients' records are in separate
databases, on networks that do not touch.

- **In transit.** The edge refuses anything older than TLS 1.3. So do both databases and the session store, which refuse a connection in
  the clear, and whose certificates each caller checks by name. The API would not start with less (`sslmode=verify-full`),
  nor without a key for its audit trail.
- **Signing in.** A password and then a code from the person's own device, always. A password alone can be exchanged for nothing.
  The realm is made from the [development one](../keycloak/ehr-realm.json) by [realm.py](realm.py), so the roles are written down once.
  The API looks too (`EHR_SECOND_FACTOR: amr=otp`): a token that does not name a code is refused, so if somebody changes the realm to
  stop asking, nobody gets in until it is put right. **A new person signs in twice**: at the first sign-in they set up their device and are asked
  for no code, so the record tells them to sign out and sign in again.
- **Secrets.** Made on the first `up`, in a directory that only you can open. Each container is given its own as files, and none is in
  its settings, where `podman inspect` would show it.
- **Rights.** The API's database user owns its tables and is no administrator. The backup's user can read and not write. Containers have no
  capabilities they do not need, and most have a read-only disk.
- **Copies.** `example.sh backup FILE` encrypts the clinical database as it is read (AES-256-GCM), for a key that no container has.
  `restore-check FILE` opens a copy and restores it to a scratch database with no network. A copy with one bit changed is refused.

**Move `offline/` off the machine.** It holds the key that signs certificates and the key that opens the copies. With it left there,
whoever takes the machine can open every copy.

**A site with its own certificate authority** gives the API that authority's file as `SSL_CERT_FILE`, or installs it in the image. Without it every
request is answered 401, "There were no decoding keys available": the API could not fetch the sign-in service's keys.

## What it does not do

- **Encryption at rest is yours.** No container can encrypt the disk it is on. Use the host's full-disk encryption (LUKS, or your
  provider's) and keep that key elsewhere. `check` says what it finds on a Linux host, and does not count it.
- **Identity and clinical content are not separated.** Names and results are in one database, in different tables. Whoever has that
  database has both. Splitting them is a change to the record's design, and nobody has decided it (OQ-UR3).
- **One machine.** Between the edge, the screens, the API and Keycloak there is plain HTTP, on networks that exist only inside this
  machine. Across machines that would need encrypting too. There is no second copy of anything to take over.
- **The API takes the sign-in service's word** for what a token says. Whoever can change the realm can make it write `otp` where no code
  was asked for, or give a person a new device.
- **The one database user also migrates**, so the running API could change its own tables. A user for each is not built.
- **Certificates last 90 days and nothing renews them.** Your own authority, or a public one, replaces the one made here.
- **A copy is not a backup plan.** There is no schedule, nothing kept off the machine and no recovery to a point in time. A copy is opened in memory,
  so this way is for small databases. See [backup](../backup/README.md).
- **Nobody watches it.** No alert, no log collection, no verification of the audit trail on a schedule ([monitoring](../monitoring/README.md)).
- **The audit trail's key is not in the copy**: without `server/audit-key`, a restored trail cannot be verified. Keep it with the offline keys.
- Not tried: a real certificate authority, a real identity provider behind Keycloak, an upgrade, load, or an attack by anybody who knows how.

What a deployment has to show before real use: [the path to production](../../governance/production-readiness.md). The rules in the United
Kingdom, and who has to do what: [the UK roadmap](../../spec/adoption/uk-roadmap.md).
