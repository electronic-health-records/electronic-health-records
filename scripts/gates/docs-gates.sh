#!/bin/sh
# Gate docs-gates (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
set -eu
cd "$(dirname "$0")/../.."
python3 scripts/check-gates.py
sh scripts/test_check_gates.sh
python3 scripts/check-gate-coverage.py
python3 scripts/test_gate_coverage.py
python3 scripts/check-versions.py
python3 scripts/test_check_versions.py
python3 scripts/check-publish-age-waivers.py
python3 scripts/test_check_publish_age_waivers.py
python3 scripts/check-image-pins.py
python3 scripts/test_check_image_pins.py
python3 scripts/check-deny-sources.py
python3 scripts/test_check_deny_sources.py
python3 scripts/test_rule_modules.py
python3 -B scripts/test_ui_lint.py
python3 scripts/test_compare_chart_import.py
