#!/usr/bin/env bash
# Draw the Rust scenes and Android controls on a dedicated emulator, as refresh.mjs asks:
#   photograph.sh capture DIRECTORY SCENE... --manifest
# Clips go to $GLOSSARY_FRAMES at $GLOSSARY_FPS. The app has an ID of its own and is removed afterwards.
cd "$(dirname "$0")/.."
source scripts/sdk.sh
serial=${ANDROID_SERIAL:-}
[[ $serial == emulator-* ]] || { echo "Set ANDROID_SERIAL to a dedicated Android emulator" >&2; exit 1; }
[[ ${1:-} == capture && $# -ge 3 ]] || { sed -n 2,3p "$0" >&2; exit 1; }
output=$2
scenes=()
for name in "${@:3}"; do [[ $name == --* ]] || scenes+=("$name"); done
device=(adb -s "$serial")
package=com.alexgorbatchev.clickclack.glossary
activity=$package/com.alexgorbatchev.clickclack.Photos
if "${device[@]}" shell pm path "$package" | grep -q package:; then
    echo "$package already exists on $serial" >&2
    exit 1
fi

mkdir -p .tmp .state "$output"
work=$(mktemp -d "$PWD/.tmp/glossary.XXXXXX")
trap 'rm -rf "$work"' EXIT
sed -e "s/package=\"com.alexgorbatchev.clickclack\"/package=\"$package\"/" \
    -e 's/<application /<application android:debuggable="true" /' \
    -e 's/android:name=".Game"/android:name="com.alexgorbatchev.clickclack.Photos"/' \
    -e 's/fullUser/portrait/' AndroidManifest.xml >"$work/AndroidManifest.xml"
bash scripts/build.sh --photos "$work/AndroidManifest.xml" "$work/photos.apk" >&2
previous_size=$("${device[@]}" shell wm size | awk '/Override size:/ {print $3}')
previous_density=$("${device[@]}" shell wm density | awk '/Override density:/ {print $3}')

previous_confirmation=$("${device[@]}" shell settings get secure immersive_mode_confirmations)
restore() {
    "${device[@]}" uninstall "$package" >/dev/null || true
    "${device[@]}" shell "wm size ${previous_size:-reset}; wm density ${previous_density:-reset}"
    if [[ $previous_confirmation == null ]]; then
        "${device[@]}" shell settings delete secure immersive_mode_confirmations >/dev/null
    elif [[ $previous_confirmation != confirmed ]]; then
        "${device[@]}" shell settings put secure immersive_mode_confirmations "$previous_confirmation"
    fi
    rm -rf "$work"
}
trap restore EXIT
# The outer screen of a foldable phone, so the panel has the size of the other pictures.
"${device[@]}" shell "wm size 1080x2342; wm density 399; settings put secure immersive_mode_confirmations confirmed; input keyevent WAKEUP; wm dismiss-keyguard"
"${device[@]}" install "$work/photos.apk" >/dev/null

drawn=()
panels=()
for name in "${scenes[@]}"; do
    if [[ $name == panel* ]]; then panels+=("$name"); else drawn+=("$name"); fi
done
if [[ ${#drawn[@]} -gt 0 ]]; then
    names=$(IFS=,; echo "${drawn[*]}")
    "${device[@]}" shell am start -W -n "$activity" --es scenes "$names" --ei fps "${GLOSSARY_FPS:-20}" >/dev/null
    for ((i = 0; i < 600; i++)); do
        if "${device[@]}" shell run-as "$package" test -f files/result; then break; fi
        if ! "${device[@]}" shell pidof "$package" >/dev/null; then break; fi
        sleep 1
    done
    "${device[@]}" shell run-as "$package" test -f files/result || { echo "Gallery did not finish" >&2; exit 1; }
    "${device[@]}" exec-out run-as "$package" cat files/result >"$work/result"
    grep -qx PASS "$work/result" || { cat "$work/result" >&2; exit 1; }
    mkdir "$work/files"
    "${device[@]}" exec-out run-as "$package" tar -cf - -C files . | tar -xf - -C "$work/files"
    cp "$work"/files/*.png "$output/"
    cp "$work/files/list" "$work/list"
    if [[ -d $work/files/frames && -n ${GLOSSARY_FRAMES:-} ]]; then
        mkdir -p "$GLOSSARY_FRAMES"
        mv "$work"/files/frames/* "$GLOSSARY_FRAMES/"
    fi
fi
for name in ${panels[@]+"${panels[@]}"}; do
    "${device[@]}" shell am force-stop "$package"
    "${device[@]}" shell am start -W -n "$activity" --es scenes "$name" >/dev/null
    # Wait for the panel, then for its entrance to finish.
    required=2
    if [[ $name != panel ]]; then required=3; fi
    for ((i = 0; i < 40; i++)); do
        windows=$("${device[@]}" shell dumpsys window windows | grep -c "Window{.*$package" || true)
        if ((windows >= required)); then break; fi
        sleep .5
    done
    ((windows >= required)) || { echo "The $name dialog did not open" >&2; exit 1; }
    rm -f "$work/last.png"
    for ((i = 0; i < 20; i++)); do
        agent-snip screen capture --adb "$serial" -o "$output/$name.png" >&2
        if [[ -f $work/last.png ]] && cmp -s "$output/$name.png" "$work/last.png"; then break; fi
        cp "$output/$name.png" "$work/last.png"
        sleep .7
    done
    echo "$name 2.634146 410 889.0926" >>"$work/list"
done
awk -v dir="$output" 'BEGIN { printf "[" }
    { printf "%s{\"name\":\"%s\",\"path\":\"%s/%s.png\",\"scale\":%s,\"logical_width\":%s,\"logical_height\":%s}", (NR > 1 ? "," : ""), $1, dir, $1, $2, $3, $4 }
    END { print "]" }' "$work/list" >"$output/manifest.json"
