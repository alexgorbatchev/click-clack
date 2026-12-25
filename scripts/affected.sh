#!/usr/bin/env bash
# Unit tests cover the Rust simulation and renderer. Device tests also drive
# that code through the Android host and its real presentation surface.
set -euo pipefail
if ! base=$(git merge-base "$1" HEAD); then
    exec just test "$2"
fi
mkdir -p .tmp
files=$(mktemp "$PWD/.tmp/affected.XXXXXX")
trap 'rm -f "$files"' EXIT
git diff --no-renames --name-only -z "$base" -- >"$files"
git ls-files --others --exclude-standard -z >>"$files"
rust=false
android=false
while IFS= read -r -d '' path; do
    case "$path" in
        src/acceptance.rs|scripts/rust-coverage.sh) rust=true ;;
        src/android.rs|src/*.java|res/*|AndroidManifest.xml|tests/*|vendor/*|notices/*|scripts/android.sh|scripts/build.sh|scripts/coverage.sh|scripts/sdk.sh|scripts/updater.sh|scripts/Sounds.java|scripts/optimize.pro)
            android=true ;;
        src/*|assets/*|Cargo.*|justfile|scripts/affected.sh)
            rust=true
            android=true ;;
    esac
done <"$files"
if $rust && $android; then
    just test "$2"
elif $rust; then
    just test-rust
elif $android; then
    just test-android "$2"
else
    echo "No affected tests"
fi
