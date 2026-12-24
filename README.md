# Click Clack

[Download Click Clack for Android](https://github.com/alexgorbatchev/click-clack/releases/latest/download/click-clack.apk) · Android 8.0 or later

An offline Android busy board with a wooden door, a toy railway, a marble run, a musical Ferris wheel, a lift, a wall of latches, a rocket and a chain-reaction wall. There are no scores, ads, accounts, network permissions or puzzles to finish.

<img src="docs/fold.png" width="100%" alt="A rocket among fireworks and flying saucers beside a wall of gadgets on an unfolded phone">

Held upright, a phone shows one toy. Turn it sideways, or open a large foldable, to play with two toys at once, one with each hand. Turning back or folding keeps the last toy you touched. The game follows the phone's auto-rotate setting, so turn that off to hold the screen still.

<img src="docs/sideways.png" width="100%" alt="A rocket in space beside a wall of gadgets on a phone held sideways">

<p>
  <img src="docs/door.png" width="24%" alt="An open wooden door with an animal looking out">
  <img src="docs/train.png" width="24%" alt="Toy train at a night crossing with a barrier lever and a bell">
  <img src="docs/marbles.png" width="24%" alt="Marble dispenser, pinwheel and three hanging bells">
  <img src="docs/wheel.png" width="24%" alt="Four animals riding a Ferris wheel with a hand crank and three switches">
</p>
<p>
  <img src="docs/lift.png" width="24%" alt="Animals waiting for a lift with four coloured buttons">
  <img src="docs/latches.png" width="24%" alt="Four small doors with different latches, one standing open with a fox behind it">
  <img src="docs/rocket.png" width="24%" alt="Fox flying a rocket among fireworks, flying saucers and planets">
  <img src="docs/wall.png" width="24%" alt="Balls bouncing around a wall with bumpers, a seesaw, a toaster, a toy box and falling dominoes">
</p>

## Play

- **Door** — Slide the red bolt left, turn the blue key sideways and pull the yellow handle. Taps also work. Close the door for a different animal. Try the handle with either lock engaged to hear it rattle.
- **Train** — Tap the signal lights to start or stop the train. Push the train in either direction, even on red. Lift the striped barrier by hand or use the yellow lever. Tap the engine for a whistle and the red button for a bell.
- **Marbles** — Pick the next colour at the bottom, then press the red dispenser. Tap the gate to release the queue. Marbles spin the pinwheel and ring three bells on their way down. Sweep a finger across the bells to play them in either direction.
- **Ferris wheel** — Flip the switches to light the bulbs. Each colour plays its own note as it passes the bell. Turn the crank or spin the wheel by hand. Quick taps add speed and holding still brakes the ride. Tap a cabin to make its passenger hop. Light the whole border to ring the bell and make everyone jump.

- **Lift** — Press a coloured button to send the lift to that floor. Whoever is riding gets off and whoever is waiting gets on. Press several buttons to queue the stops, or carry the cabin up and down by hand.
- **Latches** — Lift the hook, turn the dial to the star, press all three buttons and steer the knob around its slot. Each door pops ajar when its latch is undone. Closing a door fastens it again, and the animals trade places. Open all four for a shower of stars.
- **Rocket** — Slide the throttle to fly higher or come back down to land. Drag the sky to steer. Lift the striped guard and press the red button to launch straight into a loop. The other buttons work the lights, the landing legs, a horn, a robot arm that catches flying saucers, fireworks and a hatch full of glowing balls. Tap the saucers, planets and balls too. Each landing brings a new pilot.
- **Chain reaction** — Press the star to set off everything at once, or tap each gadget: a cannon, bumpers, a seesaw, a toaster, a toy box, dominoes, a bell, a fan and a trapdoor. Rolling balls trigger them as well, so one shot can keep the wall busy for half a minute. Hold the cannon to keep firing, or touch bare wood to drop a ball there.

Use the picture tabs to switch toys. Choosing a toy that's already on the other side swaps the two boards. The game remembers the selected toys across launches.

<img src="docs/grownups.png" width="24%" alt="Grown-ups' panel with sound, haptic and play time settings and an Exit game button">

Hold the gear for about two seconds to change sounds, haptic clicks or play time. Play is unlimited by default. A timed session ends on a moon screen. Hold the gear and choose **Start play** to begin again. The timer includes time away from the app. The hold gesture discourages accidental changes.

Android's back gesture and back button do nothing during play, so a drag from the edge of the screen can't close the game. To leave, hold the gear and choose **Exit game**. The home gesture still works. To block that too, turn on Android's app pinning.

## Build and run

Use JDK 21, Bash, just, zip, Android SDK platform 36 and Android Build Tools 36. Set ANDROID_HOME to the SDK directory and put adb on PATH.

```sh
just setup
just build
just run SERIAL
```

The universal APK in `dist/click-clack.apk` runs on Android 8.0 and later. The build uses the Android SDK directly, shrinks with R8 and generates a local signing key on the first build. Keep the ignored key in `.state/` private and preserve it for compatible updates. A separate checkout generates its own key.

## Artwork

The wooden and metal parts are Blender models in `art/`. Render named parts to `.tmp/art/` and pack them into the app with [uv](https://docs.astral.sh/uv/) and `cwebp`:

```sh
art/render games lift_front cub_frame
art/encode lift_front cub_frame
```

`art/games.py` holds the lift, latches and rocket, `art/wall.py` the chain-reaction wall, `art/swing.py` the hardware on opening doors at each angle of the swing (render `door` or `latch`), `art/wheel.py` the Ferris wheel (pack that one with `art/encode-wheel`), and `art/boards.py` everything else. `art/cutout.swift` cuts the animals out of their background on macOS.

## Interface glossary

`glossary/` names the parts, states and motions of every toy, with a picture or clip and a short code for each, such as **D08 Locked rattle**. Use the codes to ask for changes. The page is static and needs a web server:

```sh
python3 -m http.server --directory glossary/site
```

The **Screens** view shows whole screens with their parts marked. The pictures come from the game itself. After changing a part, photograph it again on a dedicated emulator, or leave out the codes to photograph everything. Whatever changed is shown before and after in `glossary/changes/index.html`. This needs Node 22 and `ffmpeg` 5.1 with libwebp and VP9.

```sh
export ANDROID_SERIAL=emulator-5554
just glossary D08
```

## Verification

Use a dedicated unlocked emulator. The test installs a separate package, sends single and simultaneous touches through the Android view, exercises all eight toys, folding, rotation and the parent timer, and removes that package afterward. It refuses to replace an existing test installation. The first check downloads checksum-pinned JaCoCo and google-java-format jars and needs curl, shasum and xmllint. It also checks that the glossary's entries, pictures and source code agree, which needs Node 22 and ffprobe, and fails when a listed part changed since its picture.

```sh
export ANDROID_SERIAL=emulator-5554
just check
just test-affected origin/main
```

The playthrough is the single test suite. Changes to source, resources, the manifest, build scripts or tests select it. JaCoCo enforces at least 90% line and method coverage over all app classes compiled from `src/`, excluding generated resource IDs, build helpers and tests. Inspect the HTML report in `.state/coverage/`.
