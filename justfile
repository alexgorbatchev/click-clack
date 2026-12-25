default:
    @just --list

setup:
    bash scripts/android.sh
    rustup target add aarch64-linux-android
    rustup component add llvm-tools clippy rustfmt

build:
    bash scripts/build.sh

# Sign the APK and generate its release feed, optionally with patches from older APKs
[positional-arguments]
release-update notes *previous:
    bash scripts/update-manifest.sh "$@"

run serial:
    adb -s {{ quote(serial) }} install -r dist/click-clack.apk
    adb -s {{ quote(serial) }} shell am start -W com.alexgorbatchev.clickclack/.Game

fmt:
    cargo fmt --all
    uvx ruff@0.17.8 format --no-cache --line-length 112 art
    bash scripts/format.sh --replace
    just --fmt --unstable

fmt-check:
    cargo fmt --all -- --check
    uvx ruff@0.17.8 format --no-cache --line-length 112 --check art
    bash scripts/format.sh --dry-run --set-exit-if-changed
    just --fmt --unstable --check

# Rebuild the mesh archive from the original Blender parts
meshes:
    uv run --no-project --python 3.13 --with bpy==5.3.1 python -B art/export.py

lint:
    uvx ruff@0.17.8 check --no-cache art
    cargo clippy --workspace --all-targets --locked -- -D warnings
    bash -c 'source scripts/android.sh && cargo clippy --locked --release --lib --target aarch64-linux-android --features glossary -- -D warnings'

docs:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked

# Run one mechanism or scene locally without instrumentation
test-game filter="":
    cargo test --locked --lib {{ quote(filter) }}

test-rust:
    bash scripts/rust-coverage.sh

test-android serial=env("ANDROID_SERIAL", ""):
    bash scripts/build.sh {{ quote(serial) }}

test serial=env("ANDROID_SERIAL", ""): test-rust (test-android serial)

test-affected base="origin/main" serial=env("ANDROID_SERIAL", ""):
    bash scripts/affected.sh {{ quote(base) }} {{ quote(serial) }}

check serial=env("ANDROID_SERIAL", ""): fmt-check lint docs glossary-check (test serial)

# Photograph the interface glossary again, on a dedicated emulator
glossary *codes:
    node glossary/refresh.mjs {{ codes }}

glossary-check:
    node glossary/refresh.mjs --offline

clean:
    cargo clean
    rm -rf dist .cache
