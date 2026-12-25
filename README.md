`Click Clack` is an offline 3D busy board for children. Nine wooden toys respond to taps, drags and spins. There are no scores, ads, accounts or puzzles to finish.

[Download Click Clack for Android](https://github.com/alexgorbatchev/click-clack/releases/latest/download/click-clack.apk) · Android 8.0 or later · 64-bit ARM

<img src="docs/fold.png" width="100%" alt="A rocket among fireworks and flying saucers beside a wall of gadgets on an unfolded phone">

# What It Does

- **Explore nine toys.** Open a door, drive a train, release marbles, spin a Ferris wheel, operate a lift, undo latches, fly a rocket, set off a chain reaction and knock down a tower.
- **Play with both hands.** Turn the phone sideways or open a large foldable to operate two different toys at once.
- **Set up play.** Choose sounds, haptic clicks, object outlines and a play timer in the grown-ups’ panel.

# How It Works

1. Tap a picture tab to choose a toy. Tap a control or drag it through its movement.
2. Turn the phone sideways with auto-rotate enabled. Use the tabs on each side to choose a second toy. Choosing the other side’s toy swaps the two boards.
3. Return to portrait or fold the phone. The last toy you touched stays on screen.

<img src="docs/sideways.png" width="100%" alt="A rocket in space beside a wall of gadgets on a phone held sideways">

<p>
  <img src="docs/door.png" width="32%" alt="An open wooden door with an animal looking out">
  <img src="docs/train.png" width="32%" alt="Toy train at a night crossing with a barrier lever and a bell">
  <img src="docs/marbles.png" width="32%" alt="Marble dispenser, pinwheel and three hanging bells">
</p>
<p>
  <img src="docs/wheel.png" width="32%" alt="Four animals riding a Ferris wheel with a hand crank and three switches">
  <img src="docs/lift.png" width="32%" alt="Animals waiting for a lift with four coloured buttons">
  <img src="docs/latches.png" width="32%" alt="Four small doors with different latches, one standing open with a fox behind it">
</p>
<p>
  <img src="docs/rocket.png" width="32%" alt="Fox flying a rocket among fireworks, flying saucers and planets">
  <img src="docs/wall.png" width="32%" alt="Balls bouncing around a wall with bumpers, a seesaw, a toaster, a toy box and falling dominoes">
  <img src="docs/yard.png" width="32%" alt="Bear driving a yellow crane with a wrecking ball and a tower of wooden blocks">
</p>

# How it Really Works

- The phone draws the toys as you play. The two boards share a limit of two million triangles per frame. When a toy moves, the game redraws the area around it and reuses the rest of the picture. Once everything settles, it stops requesting frames.
- The game stores your chosen toys, sound, vibration, object outlines, play length and timer deadline on the device. Hidden toys pause. The timer counts time away from the app.
- Everything needed for play is in the APK. Only the update feature uses the internet. It checks GitHub when a grown-up asks and downloads a new version after they choose **Update**.

# Prerequisites

- A 64-bit ARM phone or tablet running [Android](https://www.android.com/) 8.0 or later with Vulkan or OpenGL ES 3 graphics.

# Installation

Open the [Android download](https://github.com/alexgorbatchev/click-clack/releases/latest/download/click-clack.apk) on the phone and tap **Install**. Android may ask for permission to install apps from your browser. Install releases over the existing app to keep your settings.

## Getting updates

If you're on 2.0.0 or earlier, install the [latest APK](https://github.com/alexgorbatchev/click-clack/releases/latest/download/click-clack.apk) once as described above. Starting with 2.1.0 you can update from the game.

1. Hold the gear for about two seconds and tap **Check for updates** below the play times.
2. Read the changes and download size. Tap **Update** to continue or **Not now** to return to settings.
3. If Android asks for permission, tap **Open settings**, turn on **Allow from this source** for Click Clack and return to the game. Confirm the installation if Android asks.
4. Open Click Clack again after it closes. Your saved settings and toy selection carry over.

You can cancel a download before installation starts. An update check leaves the play timer running and keeps any unsaved settings in the panel.

# Quick Start

- **Door** — Slide the red bolt left, turn the blue key sideways and pull the yellow handle. Taps also work. Close the door for a different animal. Try the handle with either lock engaged to hear it rattle.
- **Train** — Tap the signal lights to start or stop the train. Push the train in either direction, even on red. Lift the striped barrier by hand or use the yellow lever. Tap the engine for a whistle and the red button for a bell.
- **Marbles** — Pick the next colour at the bottom, then press the red dispenser. Marbles roll together and bunch up against the gate. Tap it to let them through, or close it partway through the queue. Watch them lift the pinwheel as they spin it and strike the three bell clappers on their way down. Sweep a finger across the bells to play them in either direction.
- **Ferris wheel** — Flip the switches to light the bulbs. Each colour plays its own note as it passes the bell. Turn the crank or spin the wheel by hand. Quick taps add speed and holding still brakes the ride. Tap a cabin to make its passenger hop. Light the whole border to ring the bell and make everyone jump.
- **Lift** — Press a coloured button to send the lift to that floor. Whoever is riding gets off and whoever is waiting gets on. Press several buttons to queue the stops, or carry the cabin up and down by hand.
- **Latches** — Lift the hook, turn the dial to the star, press all three buttons and steer the knob around its slot. Each door pops ajar when its latch is undone. Closing a door fastens it again, and the animals trade places. Open all four for a shower of stars.
- **Rocket** — Slide the throttle to fly higher or come back down to land. Drag the sky to steer. Lift the striped guard and press the red button to launch straight into a loop. The other buttons work the lights, the landing legs, a horn, a robot arm that catches flying saucers, fireworks and a hatch full of glowing balls. Tap a ball to bat it into another one. They bounce off the rocket, its folding feet, the saucers and the planets. They drift as gravity fades. Each landing brings a new pilot.
- **Chain reaction** — Press the star to set off a sequence, or tap each gadget individually. Fire the cannon, hit the bumpers, tip the seesaw, pop the toast, open the toy box, topple the dominoes, ring the bell, spin the fan or open the trapdoor. Hold the cannon to keep firing, or touch bare wood to drop a ball. Try knocking over a domino in the middle of the row. The last tile hits the bell and swings it aside. Tap again as soon as the row stands up.
- **Wrecking Yard** — Tap the red star, the ball or the sky to knock down a tower. Drag the ball by its chain or pick up a block and toss it. Tap the bear to honk the horn. A new tower builds itself after a short pause. Tap the blue button to bring it back sooner.

# Configuration

<img src="docs/grownups.png" width="24%" alt="Grown-ups' panel with sound, haptics, object outlines, play time, the installed version and Check for updates">

Hold the gear for about two seconds to change the play settings. To make overlapping parts easier to see, tick **Object outlines** and tap **Start play**. Outlines are off by default. The light blue lines follow the moving parts on all nine toys and leave the picture buttons alone.

Play is unlimited by default. A timed session ends on a moon screen. Hold the gear and choose **Start play** to begin again. The hold gesture discourages accidental changes.

Android's back gesture and back button do nothing during play, so a drag from the edge of the screen can't close the game. To leave, hold the gear and choose **Exit game**. The home gesture still works. To block that too, turn on Android's app pinning.

# Interface glossary

The [interface glossary](docs/development.md#interface-glossary) shows the controls and motions of every toy. Refer to a part by its short code, such as **D08 Locked rattle**, when describing a change.

# Build and verification

See [Build and run](docs/development.md#build-and-run), [Artwork and rendering](docs/development.md#artwork-and-rendering) and [Verification](docs/development.md#verification) for the toolchain and commands.

# Licenses

The APK includes notices for the [GPUI renderer](notices/gpui-wgpu.txt), [Android physics lab](notices/physics-lab.txt), [Rapier and Parry](notices/rapier2d.txt) and [mobile updater](https://github.com/alexgorbatchev/gpui-mobile-updater/blob/741e123a3b4b42f5488afd339ad7e96d530549e8/LICENSE).
