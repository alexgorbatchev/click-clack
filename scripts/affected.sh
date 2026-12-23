#!/usr/bin/env bash
set -euo pipefail
# The single instrumentation suite loads the whole app, including resources and generated audio.
inputs=(src tests res AndroidManifest.xml justfile scripts)
if git rev-parse --verify HEAD >/dev/null 2>&1 && base=$(git merge-base "$1" HEAD); then
    untracked=$(git ls-files --others --exclude-standard -- "${inputs[@]}")
    if [[ -z $untracked ]] && git diff --quiet "$base" -- "${inputs[@]}"; then
        echo "No affected tests"
        exit 0
    fi
fi
echo "Selected Android playthrough and coverage"
exec just test "$2"
