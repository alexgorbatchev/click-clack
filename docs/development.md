# Building Click Clack

The Android app runs on 64-bit ARM. The Rust game draws the same 3D scene in host tests, in the Android glossary camera and in the app. GPUI presents it on Android through a shared wgpu texture. The Android host supplies the surface, raw pointers for both hands, audio, haptics and the system settings dialog.

Optional object outlines use the existing contact shadow pass. The depth test leaves each visible part’s number in the paint texture’s alpha channel. Zero skips the filter on the shelf and when outlines are off. Each toy has 255 labels. Translucent effects preserve them. Comparing nearby labels draws light blue contours even where parts meet at the same height, without tracing every bevel. This adds texture samples only when enabled and uses the same meshes, draw calls and render targets.

## Build and run

Install Rust 1.98 or later with rustup, JDK 21, Bash, just, jq, zip, Android SDK platform 36, Build Tools 36, the NDK (tested with 28.2.13676358) and platform tools. Set `ANDROID_HOME` to the SDK directory and put `adb` on `PATH`. To select a particular NDK, set `ANDROID_NDK_HOME` to its directory.

```sh
just setup
just build
adb devices
just run emulator-5554
```

Replace `emulator-5554` with your ARM64 device or emulator serial. The APK is `dist/click-clack.apk`. The first local build creates a signing key in `.state/`. Preserve it for compatible local updates. Android rejects a local build over a release signed by a different key.

## Publishing an Android update

The build takes the Rust crate, Java bridge and release tools from the same pinned [gpui-mobile-updater](https://github.com/alexgorbatchev/gpui-mobile-updater) revision. The game creates one updater per process when a grown-up first asks to check. Android manages downloads and installation. The updater verifies the file digest, app identity, newer version and signing certificate before installation.

Install unzip, xmllint, OpenSSL, shasum and sha256sum. Set `RELEASE_KEYSTORE` to the original Click Clack keystore. Its certificate must match `release-signing-cert.pem` so Android can update installed copies in place. Increase Android's version code and set the same new version name in the Android manifest and Cargo package. Write the changes for players in a Markdown file.

```sh
just release-update notes.md
```

The command signs the optimized APK, checks 16 KB alignment and verifies the signer against `release-signing-cert.pem`. It generates `dist/update.json` from the signed file and the release notes, then checks the size and digest. Running `just build` replaces the APK and removes the old feed.

To offer smaller downloads, pass one or more previously published APKs after the notes file. Use versions starting at 2.1.0, the first release that can read the feed.

Publish `dist/click-clack.apk`, `dist/update.json` and any patches printed by the command together in the latest GitHub release. Tag it with `v` followed by the version name. The game checks the [latest feed](https://github.com/alexgorbatchev/click-clack/releases/latest/download/update.json), which points to files on that tag. After publishing, open **Check for updates** on the new version and verify that it says **Up to date**.

## Artwork and rendering

The indexed meshes in `assets/toys.mesh` are checked in. To regenerate them from the Blender parts in `art/`, install [uv](https://docs.astral.sh/uv/) and run `just meshes`. The command selects Python 3.13 and Blender 5.3.1. The plush characters use the original cutouts on curved surfaces. The sky uses the original painted landscape.

One frame has a budget of 2,000,000 triangles across both boards, the picture tabs and the final screen passes. Every copy of a part counts. The renderer skips a part that would exceed the limit. Scene tests and glossary captures fail on any omission. The rendering path uses a depth buffer for visibility and contact shadows, then sends the finished image to GPUI without copying it back to the CPU. Only the tests and glossary camera read pixels back.

The renderer keeps the last finished picture. When a part moves, appears or disappears, it marks both the old and new positions for repainting. It includes shadows, light blue outlines and any neighbouring surfaces those effects sample. The two sides can update independently. A resize or a change of scale repaints the screen. For an opaque part facing the player, the renderer skips triangles that face away. A tilting door still uses the whole mesh.

After a surface is attached, the game requests 60 Hz on Android 11 or later. Android chooses the actual refresh rate. A motionless board stops scheduling animation frames until input or a change to the window wakes it.

## Physics

The marble run, chain wall, rocket and Wrecking Yard each have a Rapier 2D world. Their loose parts move in the plane of the board. The renderer places 3D meshes at the simulated positions and angles. One metre spans 100 board units, with gravity pointing down the screen. Each update divides up to 250 ms of play time into steps of at most 1/120 second. A tap first advances moving toys to the time of contact so the hit test accounts for movement since the last frame. Returning from the background starts a fresh clock. Continuous collision detection keeps fast shots on the rails.

Marbles push the pinwheel paddles and strike the three bell clappers on their way to the cup. The pinwheel axle can rise to give the marble clearance. Each bell swings on a hinge. A sensor counts the marbles that reach the cup.

On the chain wall, the last domino strikes the swinging brass bell. The hinges release their motors when the row stands upright again. The toast and toy animal slide on vertical joints. The lid, seesaw, one-way flap and trapdoors pivot on hinges. The return ramp runs behind the trapdoors so the flaps can close over a departing ball.

In flight, the hull, fins, engine and nose light move with the rocket. The landing feet follow their hinges as they fold. Balls can bounce off these moving parts, saucers and planets. Gravity fades with altitude.

In Wrecking Yard, the ball and chain share a hinge. Both deflect the blocks. A drag steers the hinge motor or pulls a block with a spring so the solver still handles collisions. Steps shrink to at most 1/240 second during a drag and for 1.1 seconds after a swing or throw. This limits overlap on fast impacts. Once the next tower is built, the simulation waits for input.

Each visible toy advances with the game clock. A queue at rest can sleep until a new marble arrives or the gate moves. Controls with a fixed path, such as the lift and sliding bolts, keep their travel limits and respond directly to gestures.

## Verification

Use a dedicated unlocked ARM64 Android emulator, a host with a graphics adapter, uv, Node 22 or later, ffmpeg with ffprobe, curl, shasum and xmllint. The first check downloads checksum-pinned JaCoCo and google-java-format jars.

```sh
export ANDROID_SERIAL=emulator-5554
just check
```

The full check runs formatting, lint, documentation, glossary validation, Rust tests and an Android playthrough. The Android test uses its own application ID, refuses to replace an existing test installation and removes its package afterward. It checks actual displayed pixels, gestures, simultaneous hands, folding, switching boards, the parent timer and reopening after exit.

Only the test APK uses a local HTTP feed on the emulator. The playthrough checks failed and successful requests, long release notes, permission prompts, dismissal, narrow screens and checking again after reopening. It stops before granting install permission. The release APK uses HTTPS.

- `just test-game wheel` runs matching Rust tests without coverage.
- `just test-affected origin/main` selects the Rust suite, Android suite or both for changed code.
- `TEST_GL=true just test-android` exercises recovery from a failed Vulkan launch through OpenGL ES.

The Rust suite requires 90% line and function coverage of the portable game and renderer. The Android-only bridge runs in the device suite. JaCoCo requires 90% line and method coverage of the Java host. Reports are in `.state/rust-coverage.txt`, `.state/rust-lines.txt` and `.state/coverage/`.

## Interface glossary

Serve `glossary/site` locally with `uv run --no-project python -m http.server --bind 127.0.0.1 --directory glossary/site`. Open [the glossary](http://127.0.0.1:8000) to search the toys or choose a hotspot in **Screens**.

To refresh changed entries, use the dedicated emulator and install agent-snip and ffmpeg with libwebp and VP9. Leave the codes out to refresh every entry.

```sh
export ANDROID_SERIAL=emulator-5554
just glossary D08
just glossary-check
```

The camera replays touches at fixed time steps in a separate build. Android supplies the parent panel. Review the pictures and clips, check the descriptions and inspect the comparison in `glossary/changes/index.html`.
