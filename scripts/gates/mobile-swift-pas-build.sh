#!/bin/sh
# Gate mobile-swift-pas-build (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
# The patient administration iOS app for the Simulator (EH-30, AC-16). Its UI tests need a booted Simulator and are not run.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
sh "$root/scripts/fetch-lily.sh" >/dev/null
LILY_SWIFT_PATH="$root/vendor/lily-design-system/lily-design-system-swift"
export LILY_SWIFT_PATH
cd "$root/modules/patient-administration-system/patient-administration-system-mobile-app-with-swift"
xcodebuild -project App/PASMobile.xcodeproj -scheme PASMobile \
  -destination 'generic/platform=iOS Simulator' -derivedDataPath "$root/target/mobile-swift-pas/DerivedData" \
  CODE_SIGNING_ALLOWED=NO -quiet build
