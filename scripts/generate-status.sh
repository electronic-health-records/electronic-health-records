#!/bin/sh
# Regenerate the GENERATED block in spec/14-implementation-status.md.
#
#   scripts/generate-status.sh           rewrite the block in place
#   scripts/generate-status.sh --check   regenerate to a temp file, diff against the committed file,
#                                        exit 1 (printing the diff) if they differ
#
# Everything is derived from the source tree with grep/find/awk: no network, no database, no
# compilation. Output is deterministic (sorted, no timestamps). POSIX sh, BSD and GNU tools.
set -eu
LC_ALL=C
export LC_ALL

ROOT=$(cd "$(dirname "$0")/.." && pwd)
STATUS="$ROOT/spec/14-implementation-status.md"
API="$ROOT/electronic-health-record-service-with-rust"
MATCHER="$ROOT/electronic-health-record-matcher-with-rust"
RCM="$ROOT/modules/revenue-cycle-management-service/revenue-cycle-management"
RCM_SERVICE="$ROOT/modules/revenue-cycle-management-service/revenue-cycle-management-service-with-rust"
RCM_UI="$ROOT/modules/revenue-cycle-management-service/revenue-cycle-management-ui-with-svelte"
UI="$ROOT/electronic-health-record-ui-with-svelte"
CDS="$ROOT/modules/clinical-decision-support"
PAS="$ROOT/modules/patient-administration-system"
PAS_UI="$PAS/patient-administration-system-ui-with-svelte"
ICU="$ROOT/modules/intensive-care-unit"
TASKS="$ROOT/tasks.md"
START='<!-- generated:start -->'
END='<!-- generated:end -->'

count_rs() {
  pat=$1; shift
  find "$@" -name '*.rs' -not -path '*/target/*' -print0 | xargs -0 cat | grep -cE "$pat" || true
}
# Use the same roots for both counts, including libraries alongside a service.
rust_test_counts() (
  total=$(count_rs '^[[:space:]]*#\[(tokio::)?test([[:space:]]|\]|\()' "$@")
  ignored=$(count_rs '^[[:space:]]*#\[ignore([[:space:]]|\]|=)' "$@")
  printf '%s total, including %s ignored\n' "$total" "$ignored"
)
count_ts() {
  pat=$1; shift
  find "$@" -name '*.ts' -not -path '*/node_modules/*' -not -path '*/.svelte-kit/*' -print0 | xargs -0 cat | grep -cE "$pat" || true
}
# The task prefixes, in the order of the table in tasks.md. A new prefix goes here too.
PREFIXES="SF ID AU RC SE DO OR IO CA AS CQ TR PN EM PA EC OS OF PC PR LC XP VC SM MT DX PM TO QA RA PI HM VW BV SG SW TT PX WL RS AX IW SC CN OE NF MA PP AN PH RD TH IH DEP TL MP CF EH AG QI RF DR DM PQ HO OM AR NA AC RV ER FH EHDS AD EAD ERV NV UR MB GN PD"
cargo_version() { sed -n 's/^version *= *"\([^"]*\)".*/\1/p' "$1" | sed -n 1p; }

generate() {
  migrations=$(find "$API/migrations" -name '*.sql' | wc -l | tr -d ' ')
  routes=$(find "$API/src/controllers" -name '*.rs' -print0 | xargs -0 cat | grep -cE '\.add\(' || true)
  svc_tests=$(rust_test_counts "$API/src" "$API/electronic-health-record-domain/src" "$API/tests")
  mat_tests=$(rust_test_counts "$MATCHER/src" "$MATCHER/tests")
  rcm_tests=$(count_rs '^[[:space:]]*#\[test' "$RCM/src" "$RCM/tests")
  rcm_service_tests=$(count_rs '^[[:space:]]*#\[(tokio::)?test' "$RCM_SERVICE/src" "$RCM_SERVICE/tests")
  rcm_vitest=$(count_ts '^[[:space:]]*(it|test)(\.each)?[(`]' "$RCM_UI/tests/unit")
  rcm_playwright=$(count_ts '^[[:space:]]*test(\.each)?\(' "$RCM_UI/tests/e2e")
  cds_tests=$(count_rs '^[[:space:]]*#\[(tokio::)?test' "$CDS")
  pas_tests=$(rust_test_counts "$PAS")
  pas_vitest=$(count_ts '^[[:space:]]*(it|test)(\.each)?[(`]' "$PAS_UI/tests/unit")
  pas_playwright=$(count_ts '^[[:space:]]*test(\.each)?\(' "$PAS_UI/tests/e2e")
  mods_tests=$(count_rs '^[[:space:]]*#\[(tokio::)?test' "$ROOT/modules/laboratory" "$ROOT/modules/pharmacy" "$ROOT/modules/emergency-department" "$ROOT/modules/operating-theatre" "$ROOT/modules/maternity-neonatal" "$ROOT/modules/paediatrics" "$ROOT/modules/task-management" "$ROOT/modules/patient-flow" "$ROOT/modules/vaccinations" "$ROOT/modules/nutrition" "$ROOT/modules/oncology" "$ROOT/modules/histology" "$ROOT/modules/pathology" "$ROOT/modules/gerontology" "$ROOT/modules/psychology" "$ROOT/modules/radiology" "$ROOT/modules/neurology" "$ROOT/modules/virology" "$ROOT/modules/haematology" "$ROOT/modules/gynaecology" "$ROOT/modules/urology" "$ROOT/modules/nephrology" "$ROOT/modules/physiology" "$ROOT/modules/kinesiology" "$ROOT/modules/immunology" "$ROOT/modules/dermatology" "$ROOT/modules/ophthalmology" "$ROOT/modules/gastroenterology" "$ROOT/modules/cardiology" "$ROOT/modules/endocrinology" "$ROOT/modules/otolaryngology" "$ROOT/modules/neonatology" "$ROOT/modules/rheumatology" "$ROOT/modules/anaesthetics" "$ROOT/modules/obstetrics" "$ROOT/modules/geriatrics" "$ROOT/modules/physical-therapy" "$ROOT/modules/hormone-therapy" "$ROOT/modules/occupational-therapy" "$ROOT/modules/speech-therapy" "$ROOT/modules/respiratory-therapy" "$ROOT/modules/cognitive-behaviour-therapy" "$ROOT/modules/chemotherapy" "$ROOT/modules/radiotherapy" "$ROOT/modules/immunotherapy" "$ROOT/modules/acupuncture" "$ROOT/modules/decimal_difference.rs")
  cpw_tests=$(rust_test_counts "$ROOT/modules/care-pathway")
  icu_tests=$(count_rs '^[[:space:]]*#\[(tokio::)?test' "$ICU")
  icu_vitest=$(count_ts '^[[:space:]]*(it|test)(\.each)?[(`]' "$ICU/intensive-care-unit-ui-with-svelte/tests/unit")
  icu_playwright=$(count_ts '^[[:space:]]*test(\.each)?\(' "$ICU/intensive-care-unit-ui-with-svelte/tests/e2e")
  vitest=$(count_ts '^[[:space:]]*(it|test)(\.each)?[(`]' "$UI/tests/unit")
  playwright=$(count_ts '^[[:space:]]*test(\.each)?\(' "$UI/tests/e2e")
  locales=$(awk '/^export const LOCALES = \[/{f=1;next} f&&/\] as const/{exit} f&&/"/{n++} END{print n+0}' "$UI/src/lib/locales.ts")
  set -- $(python3 scripts/check-hazard-log.py --counts .)
  ui_version=$(sed -n 's/^  "version": *"\([^"]*\)".*/\1/p' "$UI/package.json" | sed -n 1p)

  echo "$START"
  echo "<!-- This block is written by scripts/generate-status.sh; do not edit it by hand. -->"
  echo
  echo "**Generated facts** (counted from the source tree by \`scripts/generate-status.sh\`;"
  echo "no network, database or compilation; counts are source lines, not test runs):"
  echo
  echo "| Fact | Value | Method |"
  echo "|---|---|---|"
  echo "| Service version | $(cargo_version "$API/Cargo.toml") | \`version\` in the service \`Cargo.toml\` |"
  echo "| Matcher version | $(cargo_version "$MATCHER/Cargo.toml") | \`version\` in the matcher \`Cargo.toml\` |"
  echo "| Revenue cycle management version | $(cargo_version "$RCM/Cargo.toml") | \`version\` in the module's \`Cargo.toml\` |"
  echo "| Front-end version | $ui_version | \`version\` in the front-end \`package.json\` |"
  echo "| Migrations | $migrations | files named \`*.sql\` in \`migrations\` |"
  echo "| Route registrations | $routes | \`.add(\` calls in \`src/controllers/*.rs\` |"
  echo "| Service tests | $svc_tests | \`#[test]\`, \`#[tokio::test]\` and \`#[ignore]\` lines |"
  echo "| Matcher tests | $mat_tests | \`#[test]\`, \`#[tokio::test]\` and \`#[ignore]\` lines |"
  echo "| Revenue cycle management tests | $rcm_tests | \`#[test]\` lines in the module |"
  echo "| Revenue cycle management service tests | $rcm_service_tests | the same patterns in its service |"
  echo "| Revenue cycle management UI tests | $rcm_vitest unit, $rcm_playwright browser | \`it(\` / \`test(\` lines in its UI |"
  echo "| Clinical decision support tests | $cds_tests | \`#[test]\` and \`#[tokio::test]\` lines in the module |"
  echo "| Patient administration tests | $pas_tests | \`#[test]\`, \`#[tokio::test]\` and \`#[ignore]\` lines |"
  echo "| Patient administration UI tests | $pas_vitest unit, $pas_playwright browser | \`it(\` / \`test(\` lines in its UI |"
  echo "| Intensive care unit tests | $icu_tests | \`#[test]\` and \`#[tokio::test]\` lines in the module |"
  echo "| Forty-six pure-rule module tests (laboratory, pharmacy, emergency department, operating theatre, maternity and neonatal, paediatrics, task management, patient flow, vaccinations, nutrition, oncology, histology, pathology, gerontology, psychology, radiology, neurology, virology, haematology, gynaecology, urology, nephrology, physiology, kinesiology, immunology, dermatology, ophthalmology, gastroenterology, cardiology, endocrinology, otolaryngology, neonatology, rheumatology, anaesthetics, obstetrics, geriatrics, physical therapy, hormone therapy, occupational therapy, speech therapy, respiratory therapy, cognitive behaviour therapy, chemotherapy, radiotherapy, immunotherapy, acupuncture) | $mods_tests | \`#[test]\` lines in the forty-six modules, counting shared source once |"
  echo "| Care pathway tests (matcher, service and three vendored libraries) | $cpw_tests | \`#[test]\`, \`#[tokio::test]\` and \`#[ignore]\` lines |"
  echo "| Intensive care unit UI tests | $icu_vitest unit, $icu_playwright browser | \`it(\` / \`test(\` lines in its UI |"
  echo "| Front-end unit tests (vitest) | $vitest | \`it(\` / \`test(\` lines in \`tests/unit\` |"
  echo "| Front-end end-to-end tests (Playwright) | $playwright | \`test(\` lines in \`tests/e2e\` |"
  echo "| Hazards | $1, of which $2 open and $3 accepted or closed; $4 name a test | \`scripts/check-hazard-log.py --counts\` |"
  echo "| Locales | $locales | entries of \`LOCALES\` in \`src/lib/locales.ts\` |"
  echo
  echo "**Task boxes in [\`tasks.md\`](../tasks.md)** (ticked / open, by prefix):"
  echo
  echo "| Prefix | Ticked | Open |"
  echo "|---|---|---|"
  awk -v prefixes="$PREFIXES" '
    BEGIN {
      n = split(prefixes, order, " ")
      for (i = 1; i <= n; i++) { ticked[order[i]] = 0; open[order[i]] = 0 }
    }
    /^- \[[ x]\] \*\*[A-Z]+-[0-9]/ {
      state = substr($0, 4, 1)
      rest = $0
      sub(/^- \[[ x]\] \*\*/, "", rest)
      sub(/-.*/, "", rest)
      if (state == "x") ticked[rest]++
      else open[rest]++
    }
    END {
      tt = 0; to = 0
      for (i = 1; i <= n; i++) {
        p = order[i]
        t = ticked[p] + 0
        o = open[p] + 0
        tt += t; to += o
        printf "| %s | %d | %d |\n", p, t, o
      }
      printf "| **Total** | **%d** | **%d** |\n", tt, to
    }
  ' "$TASKS"
  echo
  echo "$END"
}

splice() { # <status file> <block file> -> stdout
  awk -v s="$START" -v e="$END" -v blk="$2" '
    $0==s { while ((getline line < blk) > 0) print line; skip=1; next }
    $0==e { skip=0; next }
    !skip { print }' "$1"
}

grep -qF "$START" "$STATUS" && grep -qF "$END" "$STATUS" || { echo "markers missing in $STATUS" >&2; exit 2; }
# Every prefix used by a task box must be counted, or its boxes silently go missing from the totals.
unknown=$(grep -oE '^- \[[ x]\] \*\*[A-Z]+-[0-9]' "$TASKS" | sed -E 's/.*\*\*([A-Z]+)-.*/\1/' | sort -u |
  grep -vxF -e "$(echo "$PREFIXES" | tr ' ' '\n')" || true)
[ -z "$unknown" ] || { echo "tasks.md uses prefix(es) not in PREFIXES: $unknown" >&2; exit 2; }
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
# An ignored test still has a test attribute. Include ignores outside the service too.
if [ "${1:-}" = --check ]; then
  mkdir -p "$tmp/service/target" "$tmp/matcher"
  printf '%s\n' '#[test]' 'fn plain() {}' '#[tokio::test(flavor = "current_thread")]' \
    '#[ignore = "fixture"]' 'async fn gated() {}' > "$tmp/service/tests.rs"
  printf '%s\n' '#[test]' '#[ignore]' 'fn slow() {}' > "$tmp/matcher/tests.rs"
  printf '%s\n' '#[test_case(1)]' '#[ignore_me]' > "$tmp/matcher/other.rs"
  cp "$tmp/service/tests.rs" "$tmp/service/target/generated.rs"
  actual=$(rust_test_counts "$tmp/service" "$tmp/matcher")
  [ "$actual" = "3 total, including 2 ignored" ] || { echo "wrong Rust test counts: $actual" >&2; exit 1; }
fi
generate > "$tmp/block"
splice "$STATUS" "$tmp/block" > "$tmp/new"

case "${1:-}" in
  --check)
    if diff -u "$STATUS" "$tmp/new"; then echo "status block is up to date"; else
      echo "spec/14-implementation-status.md is stale: run scripts/generate-status.sh" >&2; exit 1; fi ;;
  "") cat "$tmp/new" > "$STATUS" ;;
  *) echo "usage: $0 [--check]" >&2; exit 2 ;;
esac
