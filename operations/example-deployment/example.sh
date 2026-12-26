#!/bin/sh
# An example deployment on this machine: TLS 1.3 throughout, private networks, secrets in files, a second factor, and
# encrypted copies. README.md beside this file says what it shows and what it does not.
#
#   sh operations/example-deployment/example.sh up                    make the secrets if there are none, build, start
#   sh operations/example-deployment/example.sh add-user NAME ROLE    a person who may sign in; prints a first password
#   sh operations/example-deployment/example.sh check                 try what the README claims, one by one
#   sh operations/example-deployment/example.sh backup FILE           one encrypted copy of the clinical database
#   sh operations/example-deployment/example.sh restore-check FILE    open that copy and restore it to a scratch database
#   sh operations/example-deployment/example.sh status | logs [service] | down
#   sh operations/example-deployment/example.sh destroy               stop, and delete the data and the secrets
#
# NOT FOR CLINICAL USE. Never enter real patient data. It listens on 127.0.0.1 only.
#
# Settings: EHR_EXAMPLE_STATE (where the secrets are kept; .example-deployment at the repository root), EHR_EXAMPLE_PORT
# (8443), EHR_EXAMPLE_RECORD_HOST (record.example.test), EHR_EXAMPLE_SIGN_IN_HOST (sign-in.example.test), EHR_EXAMPLE_NAME (ehr-example),
# EHR_EXAMPLE_APP_NET (10.89.241, the first three parts of a free private range). EHR_EXAMPLE_API_IMAGE and
# EHR_EXAMPLE_UI_IMAGE name images to use instead of building them. All but the images are fixed by the first `up`.
# Needs: podman (with compose), openssl, python3.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
state=${EHR_EXAMPLE_STATE:-$root/.example-deployment}
case "$state" in /*) ;; *) state="$PWD/$state" ;; esac

say() { printf '== %s\n' "$*"; }
die() {
  printf 'example: %s\n' "$*" >&2
  exit 1
}
usage() {
  sed -n '5,11p' "$0" | sed 's/^# *//' >&2
  exit 2
}

load() {
  [ -f "$state/settings" ] || die "there is no example at $state: run 'example.sh up' first"
  # shellcheck disable=SC1091
  . "$state/settings"
  export EHR_EXAMPLE_NAME EHR_EXAMPLE_PORT EHR_EXAMPLE_RECORD_HOST EHR_EXAMPLE_SIGN_IN_HOST EHR_EXAMPLE_APP_NET
  export EHR_EXAMPLE_STATE="$state"
}

# Podman hands compose files to another program and says so each time.
export PODMAN_COMPOSE_WARNING_LOGS=false

compose() { podman compose -f "$here/compose.yaml" "$@"; }

# A certificate for the host names $2..., signed by the example's authority, at server/$1.crt with server/$1.key.
certificate() {
  name=$1
  shift
  names=""
  for host in "$@"; do names="$names${names:+,}DNS:$host"; done
  openssl ecparam -name prime256v1 -genkey -noout -out "$state/server/$name.key"
  printf '[req]\nprompt=no\ndistinguished_name=dn\n[dn]\nCN=%s\n' "$1" >"$state/work.cnf"
  openssl req -new -key "$state/server/$name.key" -config "$state/work.cnf" -out "$state/work.csr"
  printf 'basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\nextendedKeyUsage=serverAuth\nsubjectKeyIdentifier=hash\nauthorityKeyIdentifier=keyid\nsubjectAltName=%s\n' \
    "$names" >"$state/work.ext"
  openssl x509 -req -in "$state/work.csr" -CA "$state/server/ca.crt" -CAkey "$state/offline/ca.key" -CAcreateserial \
    -CAserial "$state/offline/ca.srl" -sha256 -days 90 -extfile "$state/work.ext" -out "$state/server/$name.crt" 2>/dev/null
  rm -f "$state/work.cnf" "$state/work.csr" "$state/work.ext"
}

secret() { openssl rand -hex "${2:-24}" | tr -d '\n' >"$state/server/$1"; }

make_secrets() {
  # The directory keeps other people on this machine out. The files in `server` are readable, because a container reads
  # its own as a user that is not the one who made them, and each container is given only the files it needs.
  (umask 077 && mkdir -p "$state/server" "$state/offline")
  umask 022
  {
    echo "EHR_EXAMPLE_NAME=${EHR_EXAMPLE_NAME:-ehr-example}"
    echo "EHR_EXAMPLE_PORT=${EHR_EXAMPLE_PORT:-8443}"
    echo "EHR_EXAMPLE_RECORD_HOST=${EHR_EXAMPLE_RECORD_HOST:-record.example.test}"
    echo "EHR_EXAMPLE_SIGN_IN_HOST=${EHR_EXAMPLE_SIGN_IN_HOST:-sign-in.example.test}"
    echo "EHR_EXAMPLE_APP_NET=${EHR_EXAMPLE_APP_NET:-10.89.241}"
  } >"$state/work.settings"
  # shellcheck disable=SC1091
  . "$state/work.settings"

  # The authority. Its key signs and is then of no use to the server, so it is kept apart.
  printf '[req]\nprompt=no\ndistinguished_name=dn\nx509_extensions=v3\n[dn]\nCN=Example deployment authority\n[v3]\nbasicConstraints=critical,CA:TRUE,pathlen:0\nkeyUsage=critical,keyCertSign,cRLSign\nsubjectKeyIdentifier=hash\n' >"$state/work.cnf"
  openssl ecparam -name prime256v1 -genkey -noout -out "$state/offline/ca.key"
  openssl req -x509 -new -key "$state/offline/ca.key" -sha256 -days 365 -config "$state/work.cnf" -out "$state/server/ca.crt"
  certificate edge "$EHR_EXAMPLE_RECORD_HOST" "$EHR_EXAMPLE_SIGN_IN_HOST"
  certificate clinical-db clinical-db
  certificate identity-db identity-db
  certificate session-store session-store

  # The key that opens the copies: never given to a container that makes them.
  printf '[req]\nprompt=no\ndistinguished_name=dn\nx509_extensions=v3\n[dn]\nCN=Example deployment backups\n[v3]\nbasicConstraints=critical,CA:FALSE\nkeyUsage=critical,keyEncipherment\nsubjectKeyIdentifier=hash\n' >"$state/work.cnf"
  openssl req -x509 -newkey rsa:3072 -nodes -sha256 -days 365 -config "$state/work.cnf" \
    -keyout "$state/offline/backup.key" -out "$state/server/backup.crt" 2>/dev/null
  rm -f "$state/work.cnf"

  for name in clinical-admin-password clinical-password backup-password identity-db-admin-password identity-password \
    identity-admin-password session-password; do secret "$name"; done
  secret audit-key 32
  openssl rand -base64 32 | tr -d '\n' >"$state/server/session-key"

  tls='sslmode=verify-full&sslrootcert=/run/secrets/ca.crt'
  database=clinical-db:5432/electronic_health_record
  printf 'postgres://ehr:%s@%s?%s' "$(cat "$state/server/clinical-password")" "$database" "$tls" >"$state/server/clinical-url"
  printf 'postgres://ehr_backup:%s@%s?%s' "$(cat "$state/server/backup-password")" "$database" "$tls" >"$state/server/backup-url"
  printf 'rediss://default:%s@session-store:6379' "$(cat "$state/server/session-password")" >"$state/server/session-url"
  cat >"$state/server/redis.conf" <<EOF
port 0
tls-port 6379
tls-protocols "TLSv1.3"
tls-cert-file /run/secrets/tls.crt
tls-key-file /run/secrets/tls.key
tls-ca-cert-file /run/secrets/ca.crt
tls-auth-clients no
requirepass $(cat "$state/server/session-password")
save ""
appendonly no
maxmemory 128mb
maxmemory-policy noeviction
EOF
  python3 "$here/realm.py" "$root/operations/keycloak/ehr-realm.json" "https://$EHR_EXAMPLE_RECORD_HOST:$EHR_EXAMPLE_PORT" \
    >"$state/server/realm.json"
  # openssl gives a private key to its owner alone, whatever the umask, and Redis would then not be able to read its own.
  chmod 644 "$state"/server/*
  # Last, so that a run that stopped half-way is not taken for a finished one.
  mv "$state/work.settings" "$state/settings"
}

up() {
  for tool in podman openssl python3; do
    command -v "$tool" >/dev/null 2>&1 || die "'$tool' is needed and was not found"
  done
  podman info >/dev/null 2>&1 || die "podman is not running (on macOS: podman machine start)"
  if [ ! -f "$state/settings" ]; then
    [ ! -e "$state" ] || die "$state exists and is not an example that was made: look at it, and remove it by hand"
    say "making the certificates, keys and passwords in $state"
    make_secrets
  fi
  load
  if [ -z "${EHR_EXAMPLE_API_IMAGE:-}" ]; then
    say "building the API's image (many minutes the first time)"
    podman build -q -f "$root/electronic-health-record-service-with-rust/Containerfile" \
      -t localhost/electronic-health-record-service:example "$root" >/dev/null
  fi
  if [ -z "${EHR_EXAMPLE_UI_IMAGE:-}" ]; then
    say "building the screens' image"
    podman build -q -f "$root/electronic-health-record-ui-with-svelte/Containerfile" \
      -t localhost/electronic-health-record-ui:example "$root" >/dev/null
  fi
  say "starting"
  compose up -d --wait
  cat <<EOF

The record:  https://$EHR_EXAMPLE_RECORD_HOST:$EHR_EXAMPLE_PORT
To open it in a browser on this machine, add this line to its hosts file, and trust $state/server/ca.crt:
  127.0.0.1 $EHR_EXAMPLE_RECORD_HOST $EHR_EXAMPLE_SIGN_IN_HOST
Nobody can sign in yet: example.sh add-user NAME ROLE

Move $state/offline off this machine: it holds the key that signs certificates and the key that opens the copies.
EOF
}

# Keycloak's own administration tool, inside its container: the edge does not let the console out.
kcadm() { compose exec -T identity /opt/keycloak/bin/kcadm.sh "$@" --config /tmp/kcadm.config; }

add_user() {
  name=$1
  role=$2
  case "$name" in *[!a-z0-9.-]* | "") die "a name is small letters, digits, dots and hyphens" ;; esac
  # Read from the mounted secret inside the container, so it is not on this machine's list of processes.
  compose exec -T identity bash -ec '/opt/keycloak/bin/kcadm.sh config credentials --config /tmp/kcadm.config \
    --server http://localhost:8080 --realm master --user admin --password "$(cat /run/secrets/admin_password)"' >/dev/null 2>&1 ||
    die "the sign-in service did not accept its administrator"
  kcadm get "roles/$role" -r ehr >/dev/null 2>&1 || die "there is no role '$role' (operations/keycloak/role-map.json lists them)"
  [ -z "$(kcadm get users -r ehr -q "username=$name" -q exact=true --fields id --format csv --noquotes)" ] ||
    die "there is a '$name' already"
  kcadm create users -r ehr -s "username=$name" -s "email=$name@example.test" -s emailVerified=true -s enabled=true \
    -s firstName=Example -s "lastName=$name" -s 'requiredActions=["UPDATE_PASSWORD","CONFIGURE_TOTP"]' >/dev/null 2>&1
  first=$(openssl rand -hex 10)
  kcadm set-password -r ehr --username "$name" --new-password "$first" --temporary >/dev/null
  kcadm add-roles -r ehr --uusername "$name" --rolename "$role" >/dev/null
  compose exec -T identity rm -f /tmp/kcadm.config
  echo "$name may sign in once with this password, and is then asked for a new one and for a second factor."
  echo "The record opens at the next sign-in, the first that asks for a code: sign out, and sign in again."
  echo "$first"
}

backup() {
  [ ! -e "$1" ] || die "$1 exists: a copy is never written over"
  # A copy that did not finish is not left where it would be taken for one.
  if (umask 077 && compose --profile backup run --rm -T backup >"$1.unfinished") && [ -s "$1.unfinished" ]; then
    mv "$1.unfinished" "$1"
  else
    rm -f "$1.unfinished"
    die "no copy was made"
  fi
  say "wrote $1"
}

restore_check() {
  [ -s "$1" ] || die "there is no copy at $1"
  [ -f "$state/offline/backup.key" ] || die "the key that opens copies is not at $state/offline/backup.key"
  scratch="$EHR_EXAMPLE_NAME-restore-check"
  image=$(sh "$root/scripts/image.sh" postgres "$here/compose.yaml")
  trap 'podman rm -f "$scratch" >/dev/null 2>&1 || true' EXIT INT TERM
  # A database of its own, with no network, whose data goes when it stops.
  podman run -d --rm --name "$scratch" --network none --tmpfs /var/lib/postgresql \
    -e POSTGRES_PASSWORD="$(openssl rand -hex 16)" -e POSTGRES_USER=ehr "$image" >/dev/null
  i=0
  # The image starts the server twice; only the second listens on an address.
  until podman exec "$scratch" pg_isready -q -h 127.0.0.1 -U ehr; do
    i=$((i + 1))
    [ "$i" -lt 60 ] || die "the scratch database did not start"
    sleep 1
  done
  podman exec "$scratch" createdb -U ehr restored
  podman cp "$state/offline/backup.key" "$scratch:/tmp/backup.key" >/dev/null
  podman cp "$1" "$scratch:/tmp/copy" >/dev/null
  # Opened to a file first: the decryption's last step is what says that nothing was changed, so nothing is restored
  # before it has passed.
  podman exec "$scratch" bash -ec 'openssl cms -decrypt -binary -inform DER -in /tmp/copy -inkey /tmp/backup.key -out /tmp/opened' ||
    die "the copy did not open: it was changed, or was made for another key"
  podman exec "$scratch" pg_restore -U ehr -d restored --no-owner --no-privileges --exit-on-error /tmp/opened
  rows=$(podman exec "$scratch" psql -U ehr -d restored -AtXc 'SELECT count(*) FROM audit_events')
  podman exec "$scratch" psql -U ehr -d restored -AtXc 'DELETE FROM audit_events' >/dev/null 2>&1 &&
    [ "$rows" != 0 ] && die "the restored audit trail can be deleted from"
  say "the copy opened and was restored; $rows rows in its audit trail"
}

command=${1:-}
[ $# -eq 0 ] || shift
case "$command" in
  up) [ $# -eq 0 ] || usage; up ;;
  add-user) [ $# -eq 2 ] || usage; load; add_user "$1" "$2" ;;
  check) [ $# -eq 0 ] || usage; load; exec python3 "$here/check.py" "$state" ;;
  backup) [ $# -eq 1 ] || usage; load; backup "$1" ;;
  restore-check) [ $# -eq 1 ] || usage; load; restore_check "$1" ;;
  status) load; compose ps ;;
  logs) load; compose logs "$@" ;;
  down) load; compose --profile backup down ;;
  destroy)
    load
    compose --profile backup down --volumes
    rm -rf "$state/server" "$state/offline" "$state/settings"
    rmdir "$state"
    ;;
  *) usage ;;
esac
