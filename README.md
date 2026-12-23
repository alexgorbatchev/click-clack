# Click Clack

[Download Click Clack for Android](https://github.com/alexgorbatchev/click-clack/releases/latest/download/click-clack.apk) · Android 8.0 or later

An offline Android busy board. Open the game in portrait and play immediately. There are no scores, ads, accounts, network permissions or puzzles to finish.

<p>
  <img src="docs/door.png" width="32%" alt="Fox peeking through a door with a sliding bolt and a blue key">
  <img src="docs/train.png" width="32%" alt="Toy train crossing at night with a barrier lever and a bell">
  <img src="docs/marbles.png" width="32%" alt="Marbles waiting at a gate above a pinwheel and ramps">
</p>

## Play

- **Door** — Slide the red bolt left, turn the blue key sideways and pull the yellow handle. Taps also work. Close the door for a different animal. Try the handle with either lock engaged to hear it rattle.
- **Train** — Tap the signal lights to start or stop the train. Move the yellow lever to raise or lower the barrier. Tap the engine for a whistle and the red button for a bell.
- **Marbles** — Pick the next colour at the bottom, then press the red dispenser. Tap the gate on the first ramp to release the queue. Spin the wheel by hand or let the marbles do it.

The picture tabs switch toys. The last tab is remembered across launches.

Hold the gear for about two seconds to change sounds, haptic clicks or play time. Play is unlimited by default. A timed session ends on a moon screen. Hold the gear and choose **Start play** to begin again. The timer includes time away from the app. The hold gesture discourages accidental changes and does not restrict access to Android itself.

## Build and run

Use JDK 21, Bash, just, zip, Android SDK platform 36 and Android Build Tools 36. Set ANDROID_HOME to the SDK directory and put adb on PATH.

```sh
just setup
just build
just run SERIAL
```

The universal APK in `dist/click-clack.apk` runs on Android 8.0 and later. The build uses the Android SDK directly, shrinks with R8 and generates a local signing key on the first build. Keep the ignored key in `.state/` private and preserve it for compatible updates. A separate checkout generates its own key.

## Verification

Use a dedicated unlocked emulator. The test installs a separate package, sends touch events through the Android view, exercises each board and the parent timer, and removes that package afterward. It refuses to replace an existing test installation. The first check downloads checksum-pinned JaCoCo and google-java-format jars and needs curl, shasum and xmllint.

```sh
export ANDROID_SERIAL=emulator-5554
just check
just test-affected origin/main
```

The playthrough is the single test suite. Changes to source, resources, the manifest, build scripts or tests select it. JaCoCo enforces at least 90% line and method coverage over all app classes compiled from `src/`, excluding generated resource IDs, build helpers and tests. Inspect the HTML report in `.state/coverage/`.
