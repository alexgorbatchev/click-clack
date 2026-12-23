set -euo pipefail
sdk=${ANDROID_HOME:-$HOME/Library/Android/sdk}
latest() { find "$1" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -1; }
tools=$(latest "$sdk/build-tools")
platform="$sdk/platforms/android-36/android.jar"
test -x "$tools/d8" && test -f "$platform" || { echo "Set ANDROID_HOME and install Android SDK platform 36 and build tools" >&2; exit 1; }
