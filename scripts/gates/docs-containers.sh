#!/bin/sh
# Gate docs-containers (PD-5): validate Containerfiles, compose port bindings, supply-chain and exception CSVs,
# and run self-tests for check-containers.py and check-image-vulns.py.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
python3 scripts/check-containers.py --self-test
python3 scripts/check-containers.py
python3 scripts/check-image-vulns.py --self-test
python3 -B scripts/check-compose-settings.py --self-test
python3 -B scripts/check-compose-settings.py
