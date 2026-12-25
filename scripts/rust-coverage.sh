#!/usr/bin/env bash
# Instrument just this crate. The Android host is exercised by the device playthrough.
set -euo pipefail
tools="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | awk '/^host:/ { print $2 }')/bin"
if [[ ! -x "$tools/llvm-cov" ]]; then
    echo "Install Rust's coverage tools with rustup component add llvm-tools" >&2
    exit 1
fi
mkdir -p .state .tmp
work=$(mktemp -d "$PWD/.tmp/coverage.XXXXXX")
trap 'rm -rf "$work"' EXIT
TMPDIR=$work cargo rustc --locked --tests --message-format=json-render-diagnostics -- -C instrument-coverage > "$work/build"
exe=$(node -e '
    for (const line of require("fs").readFileSync(process.argv[1],"utf8").trim().split("\n")) {
        const {executable} = JSON.parse(line)
        if (executable) console.log(executable)
    }
' "$work/build")
LLVM_PROFILE_FILE="$work/game.profraw" "$exe"
"$tools/llvm-profdata" merge -sparse "$work/game.profraw" -o "$work/game.profdata"
options=("$exe" "-instr-profile=$work/game.profdata" "-ignore-filename-regex=/acceptance.rs$" src)
"$tools/llvm-cov" report "${options[@]}" | tee .state/rust-coverage.txt
"$tools/llvm-cov" show "${options[@]}" > .state/rust-lines.txt
awk '/^TOTAL/ { pass=($7+0 >= 90 && $10+0 >= 90) } END { exit !pass }' .state/rust-coverage.txt
