#!/usr/bin/env bash
set -euo pipefail
mkdir -p .cache
if [[ ! -f .cache/format.jar ]]; then
    curl -fsSL https://repo.maven.apache.org/maven2/com/google/googlejavaformat/google-java-format/1.25.2/google-java-format-1.25.2-all-deps.jar -o .cache/format.jar
fi
echo '25157797a0a972c2290b5bc71530c4f7ad646458025e3484412a6e5a9b8c9aa6  .cache/format.jar' | shasum -a256 -c -
java -jar .cache/format.jar "$@" src/*.java tests/*.java scripts/*.java glossary/*.java
