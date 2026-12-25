#!/bin/bash
# Run once, by the PostgreSQL image, when the data directory is first made. The service's own user owns its database and
# is not a superuser. Where there is a backup password, a second user may read everything and write nothing.
set -euo pipefail
psql -v ON_ERROR_STOP=1 -U postgres -d postgres -v db="$EHR_EXAMPLE_DB_NAME" -v owner="$EHR_EXAMPLE_DB_USER" \
  -v password="$(cat /run/secrets/user_password)" <<'SQL'
CREATE ROLE :"owner" LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE PASSWORD :'password';
CREATE DATABASE :"db" OWNER :"owner";
REVOKE ALL ON DATABASE :"db" FROM PUBLIC;
SQL
if [ -f /run/secrets/backup_password ]; then
  psql -v ON_ERROR_STOP=1 -U postgres -d postgres -v db="$EHR_EXAMPLE_DB_NAME" \
    -v password="$(cat /run/secrets/backup_password)" <<'SQL'
CREATE ROLE ehr_backup LOGIN NOSUPERUSER PASSWORD :'password';
GRANT CONNECT ON DATABASE :"db" TO ehr_backup;
GRANT pg_read_all_data TO ehr_backup;
SQL
fi
