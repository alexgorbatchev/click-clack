default:
    @just --list

setup:
    bash scripts/sdk.sh

build:
    bash scripts/build.sh

run serial:
    adb -s {{ quote(serial) }} install -r dist/click-clack.apk
    adb -s {{ quote(serial) }} shell am start -W com.alexgorbatchev.clickclack/.Game

fmt:
    bash scripts/format.sh --replace
    just --fmt --unstable

fmt-check:
    bash scripts/format.sh --dry-run --set-exit-if-changed
    just --fmt --unstable --check

test serial=env("ANDROID_SERIAL", ""):
    bash scripts/build.sh {{ quote(serial) }}

test-affected base="origin/main" serial=env("ANDROID_SERIAL", ""):
    bash scripts/affected.sh {{ quote(base) }} {{ quote(serial) }}

check serial=env("ANDROID_SERIAL", ""): fmt-check glossary-check (test serial)

# Photograph the interface glossary again, on a dedicated emulator
glossary *codes:
    node glossary/refresh.mjs {{ codes }}

glossary-check:
    node glossary/refresh.mjs --offline

clean:
    rm -rf dist .cache
