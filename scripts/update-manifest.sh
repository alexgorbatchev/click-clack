#!/usr/bin/env bash
# Attach the signed APK, update.json and any patches printed here to one release.
source scripts/android.sh
: "${RELEASE_KEYSTORE:?Point RELEASE_KEYSTORE at the release keystore}"
notes=$1
shift
version=$(cargo metadata --no-deps --locked --format-version 1 | jq -er '.packages[] | select(.name == "click-clack") | .version')
android=$(xmllint --xpath 'string(/manifest/@*[local-name()="versionName"])' AndroidManifest.xml)
[[ $version == "$android" ]] || { echo "Android version $android differs from game version $version" >&2; exit 1; }
updater=$(bash scripts/updater.sh)
command -v sha256sum >/dev/null || { echo "Install sha256sum to generate the update feed" >&2; exit 1; }
args=(--notes "$notes" --base-url "https://github.com/alexgorbatchev/click-clack/releases/download/v$version")
for apk in "$@"; do args+=(--previous "$apk"); done
bash scripts/build.sh
feed=$(mktemp "$PWD/dist/.update.XXXXXX")
trap 'rm -f "$feed"' EXIT
CARGO_TARGET_DIR="$PWD/target/apk-patch" "$updater/scripts/manifest.sh" "${args[@]}" --output "$feed" dist/click-clack.apk
digest=$(shasum -a 256 dist/click-clack.apk | cut -c1-64)
jq -e --arg digest "$digest" --argjson size "$(wc -c <dist/click-clack.apk)" \
    '.apks["arm64-v8a"] | .sha256 == $digest and .size == $size' "$feed" >/dev/null
mv "$feed" dist/update.json
