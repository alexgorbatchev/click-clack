#!/usr/bin/env bash
set -euo pipefail
mkdir -p .cache
if [[ ! -f .cache/format-2.0.0.jar ]]; then
    curl -fsSL https://repo.maven.apache.org/maven2/com/google/googlejavaformat/google-java-format/2.0.0/google-java-format-2.0.0-all-deps.jar -o .cache/format-2.0.0.jar
fi
echo 'c78feb48c549fa7114b7ea11db3b456808f7b371ffe84e6643a44dd2f9588639  .cache/format-2.0.0.jar' | shasum -a256 -c -
java -jar .cache/format-2.0.0.jar "$@" src/*.java tests/*.java scripts/*.java glossary/*.java
