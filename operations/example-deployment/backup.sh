#!/bin/bash
# Write one encrypted copy of the clinical database to standard output. It is encrypted as it is read, with AES-256-GCM,
# for the certificate in backup.crt, whose key is not on this machine: somebody who takes the server, or the copies, has
# nothing they can open. Nothing is written to disk in the clear.
set -euo pipefail
pg_dump --format=custom --no-password "$(cat /run/secrets/backup_url)" |
  openssl cms -encrypt -binary -stream -aes-256-gcm -outform DER -recip /run/secrets/backup.crt
