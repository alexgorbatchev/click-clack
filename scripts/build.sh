#!/usr/bin/env bash
source scripts/sdk.sh
mkdir -p .tmp .state dist
work=$(mktemp -d "$PWD/.tmp/package.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir "$work"/{gen,classes,assets}
java scripts/Sounds.java "$work/assets"
manifest=AndroidManifest.xml
apk=dist/click-clack.apk
if [[ $# -gt 0 ]]; then
    source scripts/coverage.sh
    prepare "$1"
fi
"$tools/aapt2" compile --dir res -o "$work/res.zip"
"$tools/aapt2" link -I "$platform" --manifest "$manifest" -A "$work/assets" --custom-package com.alexgorbatchev.clickclack --java "$work/gen" -o "$work/app.apk" "$work/res.zip"
javac --release 11 -g -classpath "$platform" -d "$work/classes" src/*.java "$work"/gen/com/alexgorbatchev/clickclack/R.java
inputs=("$work"/classes/com/alexgorbatchev/clickclack/*.class)

if [[ $# -gt 0 ]]; then
    instrument
    "$tools/d8" --release --min-api 26 --lib "$platform" --output "$work" "${inputs[@]}"
else
    java -cp "$tools/lib/d8.jar" com.android.tools.r8.R8 --release --min-api 26 --lib "$platform" --pg-conf scripts/optimize.pro --pg-map-output .state/mapping.txt --output "$work" "${inputs[@]}"
fi
(cd "$work" && zip -q app.apk classes*.dex)
"$tools/zipalign" -f 4 "$work/app.apk" "$apk"
key=.state/local.keystore
umask 077
if [[ ! -f $key ]]; then
    keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias androiddebugkey -dname 'CN=Click Clack Local' -keyalg RSA -validity 10000
fi
"$tools/apksigner" sign --v4-signing-enabled false --ks "$key" --ks-pass pass:android "$apk"
"$tools/apksigner" verify "$apk"
if [[ $# -gt 0 ]]; then run_tests; fi
