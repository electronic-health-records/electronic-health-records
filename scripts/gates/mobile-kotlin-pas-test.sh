#!/bin/sh
# Gate mobile-kotlin-pas-test (LC-3): the one definition, run by .github/workflows/ci.yml and scripts/ci-local.sh.
# The patient administration Android app's tests (EH-30, AC-16): the core on the JVM and the screens under Robolectric.
set -eu
root="$(cd "$(dirname "$0")/../.." && pwd)"
sh "$root/scripts/fetch-lily.sh" >/dev/null
LILY_KOTLIN_PATH="$root/vendor/lily-design-system/lily-design-system-kotlin"
export LILY_KOTLIN_PATH
if [ -n "${JAVA_HOME:-}" ] && [ ! -x "$JAVA_HOME/bin/java" ]; then unset JAVA_HOME; fi
if [ -n "${ANDROID_HOME:-}" ] && [ ! -d "$ANDROID_HOME" ]; then unset ANDROID_HOME; fi
if [ -z "${ANDROID_HOME:-}" ] && [ -d "$HOME/Library/Android/sdk" ]; then ANDROID_HOME="$HOME/Library/Android/sdk"; export ANDROID_HOME; fi
cd "$root/modules/patient-administration-system/patient-administration-system-mobile-app-with-kotlin"
grep -Eq '^distributionSha256Sum=[0-9a-f]{64}$' gradle/wrapper/gradle-wrapper.properties ||
  { echo "gradle-wrapper.properties names no distributionSha256Sum (CQ-42)" >&2; exit 1; }
./gradlew --no-configuration-cache :core:test :app:testDebugUnitTest
