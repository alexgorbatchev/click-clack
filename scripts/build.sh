#!/usr/bin/env bash
# Package the same release-mode native library in the app and the instrumented playthrough.
source scripts/android.sh
mkdir -p .tmp .state dist
work=$(mktemp -d "$PWD/.tmp/package.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$work"/{gen,classes,assets}
manifest=AndroidManifest.xml
apk=dist/click-clack.apk
key=${RELEASE_KEYSTORE:-.state/local.keystore}
features=(--release --lib)
sources=(src/*.java)
if [[ ${1:-} == --photos ]]; then
    features+=(--features glossary)
    sources+=(glossary/Photos.java)
    manifest=$2
    apk=$3
    key=.state/local.keystore
elif [[ $# -gt 0 ]]; then
    key=.state/local.keystore
    source scripts/coverage.sh
    prepare "$1"
fi

abi=arm64-v8a
target=aarch64-linux-android
mkdir -p "$work/lib/$abi"
TMPDIR=$work cargo build --locked --target "$target" "${features[@]}"
updater=$(bash scripts/updater.sh)
sources+=("$updater"/android/java/io/github/alexgorbatchev/updater/*.java)
"$llvm/llvm-strip" -o "$work/lib/$abi/libclick_clack.so" "target/$target/release/libclick_clack.so"
java scripts/Sounds.java "$work/assets"
cp -R notices "$work/assets/"
cp "$updater/LICENSE" "$work/assets/notices/gpui-mobile-updater.txt"
"$tools/aapt2" compile --dir res -o "$work/res.zip"
"$tools/aapt2" link -I "$platform" --manifest "$manifest" -A "$work/assets" --custom-package com.alexgorbatchev.clickclack --java "$work/gen" -o "$work/app.apk" "$work/res.zip"
javac --release 11 -g -classpath "$platform" -d "$work/classes" "${sources[@]}" "$work"/gen/com/alexgorbatchev/clickclack/R.java
inputs=("$work"/classes/com/alexgorbatchev/clickclack/*.class)

if [[ $# -gt 0 && $1 != --photos ]]; then instrument; fi
inputs+=("$work"/classes/io/github/alexgorbatchev/updater/*.class)
if [[ $# -gt 0 ]]; then
    "$tools/d8" --release --min-api 26 --lib "$platform" --output "$work" "${inputs[@]}"
else
    java -cp "$tools/lib/d8.jar" com.android.tools.r8.R8 --release --min-api 26 --lib "$platform" --pg-conf scripts/optimize.pro --pg-map-output .state/mapping.txt --output "$work" "${inputs[@]}"
fi
(cd "$work" && zip -q app.apk classes*.dex && zip -q -0 app.apk lib/*/*.so)
# A fresh APK invalidates the size and digest in the previous release feed.
if [[ $# -eq 0 ]]; then rm -f dist/update.json; fi
"$tools/zipalign" -f -P 16 4 "$work/app.apk" "$apk"
umask 077
if [[ ! -f $key ]]; then
    [[ $key == .state/local.keystore ]] || { echo "Signing key not found" >&2; exit 1; }
    keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias androiddebugkey -dname 'CN=Click Clack Local' -keyalg RSA -validity 10000
fi
"$tools/apksigner" sign --v4-signing-enabled false --ks "$key" --ks-pass pass:android "$apk"
"$tools/zipalign" -c -P 16 4 "$apk"
"$tools/apksigner" verify "$apk"
if [[ $# -gt 0 ]]; then
    if [[ $1 != --photos ]]; then run_tests; fi
elif [[ -n ${RELEASE_KEYSTORE:-} ]]; then
    wanted=$(openssl x509 -in release-signing-cert.pem -outform der | shasum -a 256 | cut -d ' ' -f1)
    "$tools/apksigner" verify --print-certs "$apk" | grep -F "Signer #1 certificate SHA-256 digest: $wanted"
fi
