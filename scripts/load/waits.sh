# Sourced by run-local.sh. Keep query errors and partial rows out of the report.
sample_waits() {
  echo attempt >>"$logs/wait-samples.txt"
  if rows=$("$psql" -v ON_ERROR_STOP=1 -At -F "$(printf '\t')" -d "$DB_URL" -c "SELECT coalesce(wait_event_type, 'CPU'), coalesce(wait_event, 'running')
      FROM pg_stat_activity WHERE datname = current_database() AND state = 'active' AND pid <> pg_backend_pid()" 2>/dev/null); then
    if [ -n "$rows" ]; then printf '%s\n' "$rows" >>"$logs/waits.tsv"; fi
    echo ok >>"$logs/wait-samples.txt"
  fi
}

report_waits() {
  awk '/^attempt$/ { n++ } /^ok$/ { ok++ }
    END {
      printf "Database waits: %d attempted, %d successful, %d failed or interrupted.\n", n, ok, n-ok
      if (!ok) print "Wait sampling unavailable."
      else if (n>ok) print "Partial wait sample."
    }' "$logs/wait-samples.txt"
  if [ -s "$logs/waits.tsv" ]; then
    echo "Lock advisory includes the audit chain lock. CPU means running."
    sort "$logs/waits.tsv" | uniq -c | sort -rn
  elif grep -q '^ok$' "$logs/wait-samples.txt"; then
    echo "Successful queries observed no busy sessions."
  fi
}
