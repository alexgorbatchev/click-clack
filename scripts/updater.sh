#!/usr/bin/env bash
# Resolve the Java sources and publishing tools from the same revision Cargo builds.
set -euo pipefail
cargo metadata --locked --format-version 1 --filter-platform aarch64-linux-android |
    jq -er '.packages[] | select(.name == "gpui-mobile-updater") | .manifest_path | rtrimstr("/Cargo.toml")'
