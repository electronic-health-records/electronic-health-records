# shellcheck shell=sh
# Sourced by the modules' database gates (AD-40): a PostgreSQL 19 of their own in Podman, on loopback, in memory, removed
# when the gate ends. It leaves the module's own test database and any other on this machine alone.
#
#   root=<the repository root>; . "$root/scripts/throwaway-postgres.sh"
#   throwaway_postgres <gate name> <port> <user> <password> <database>
#
# then `$throwaway_container` names the container and the URL is postgres://<user>:<password>@127.0.0.1:<port>/<database>.
throwaway_container=""
throwaway_clean_up() {
  [ -z "$throwaway_container" ] || podman rm -f "$throwaway_container" >/dev/null 2>&1 || true
}

throwaway_postgres() {
  throwaway_container="ehr-$1-$$"
  trap throwaway_clean_up EXIT
  trap 'throwaway_clean_up; exit 130' INT TERM
  throwaway_image="$(sh "$root/scripts/image.sh" postgres)"
  podman run -d --name "$throwaway_container" -p "127.0.0.1:$2:5432" --tmpfs /var/lib/postgresql \
    -e "POSTGRES_USER=$3" -e "POSTGRES_PASSWORD=$4" -e "POSTGRES_DB=$5" \
    "$throwaway_image" >/dev/null
  # Ready when it answers on TCP: the image's first start restarts it once, on the socket only.
  throwaway_tries=0
  until podman exec "$throwaway_container" pg_isready -h 127.0.0.1 -U "$3" -d "$5" >/dev/null 2>&1; do
    throwaway_tries=$((throwaway_tries + 1))
    if [ "$throwaway_tries" -gt 60 ]; then
      podman logs "$throwaway_container" >&2 || true
      echo "$1: PostgreSQL did not start" >&2
      exit 2
    fi
    sleep 1
  done
}
