#!/bin/sh
# Gate mobile-swift-pas-test (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
# The patient administration iOS app's tests (EH-30, AC-16). The floor is what was measured when the gate was written.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
sh "$root/scripts/fetch-lily.sh" >/dev/null
LILY_SWIFT_PATH="$root/vendor/lily-design-system/lily-design-system-swift"
export LILY_SWIFT_PATH
cd "$root/modules/patient-administration-system/patient-administration-system-mobile-app-with-swift"
swift test --enable-code-coverage
python3 "$root/scripts/check-mobile-coverage.py" swift 89 "$(swift test --show-codecov-path)" "$(pwd -P)/Sources"
