#!/bin/sh
# Gate mobile-swift-test (MP-2, MP-4): the iOS app's core and views, `swift test` on macOS, with a floor on the lines they run (AD-43). Needs Xcode.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
sh "$root/scripts/fetch-lily.sh" >/dev/null
cd "$root/electronic-health-record-mobile-app-with-swift"
swift test --enable-code-coverage
python3 "$root/scripts/check-mobile-coverage.py" swift 98 "$(swift test --show-codecov-path)" "$(pwd -P)/Sources"
