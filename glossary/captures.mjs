// How to photograph each entry of site/entries.js. `node refresh.mjs --help` lists the commands.
// The game draws every board on the emulator. Android supplies the panel and the icon.

// A box measured from the corner of the toy on an upright screen, like the numbers in src/.
const box = (x, y, width, height) => ({ x: x + 5, y: y + 15.7, width, height });
const upright = { x: 0, y: 0, width: 409, height: 888 };
const whole = box(0, 0, 400, 676);

const background = "#24160e";
// Android rounds the shade behind dialogs by a single level. Lossy WebP spreads
// those pixels across whole blocks, so keep the grown-ups' dialogs lossless.
const phone = (scene) => ({
  scene: `phone/${scene}`,
  quality: scene.startsWith("panel") ? undefined : 88,
});

// Track the functions that move and draw each part.
const at = (name, ...functions) => functions.map((fn) => `src/${name}.rs#fn ${fn}(`);
const panel = (...lines) => lines.map((line) => `src/Game.java#${line}`);

// A still outlines its part, unless it shows a whole screen or toy.
const still = (source, scene, target) => ({
  source,
  ...phone(scene),
  target,
  spotlight: true,
  background,
});
const view = (source, scene, target) => ({ source, ...phone(scene), target, padding: 10, background });
const update = (state, height) => view(
  [
    ...panel("final class UpdateDialog", "void updateStatus(", "final class DialogBody"),
    ...at("updates", "panel", "size", "failure"),
    "glossary/driver.rs#fn update_example(",
  ],
  `panel-${state}`,
  { x: 24, y: 470 - height / 2, width: 361, height },
);
const clip = (source, scene, seconds, poster) => ({ source, ...phone(scene), seconds, poster, background });

// A screen marks the stills of its scene. `parts` adds the places of entries shown by a clip.
const screen = (scene, parts = {}) => ({ ...phone(scene), parts });

export default {
  // The project. `scenes` commands run here and `source` paths start here.
  root: new URL("..", import.meta.url),
  scenes: { phone: ["bash", "glossary/photograph.sh"] },
  scale: 2,
  fps: 20,

  // The wood behind every toy, and how every part gets its light and shadow.
  shared: [
    "src/scene.rs",
    "src/solid.wgsl",
    "src/finish.wgsl",
    "src/damage.rs",
    "src/meshes.rs",
    "src/renderer.rs",
    "src/mechanisms.rs",
    "assets/toys.mesh",
    ...at("shelf", "background"),
  ],

  screens: {
    "Front door": screen("door-shut", {
      D02: box(76, 41, 247, 249),
      D03: box(48, 304, 281, 134),
      D05: box(53, 483, 126, 123),
      G01: box(334, 793, 52, 53),
    }),
    "Open door": screen("door-open"),
    "Door with outlines": screen("door-outlined"),
    Train: screen("train-stopped", {
      T05: box(146, 140, 250, 176),
      T07: box(50, 446, 88, 200),
      T08: box(174, 443, 190, 192),
    }),
    "Train on green": screen("train-coaches"),
    Marbles: screen("marbles-waiting", {
      M04: box(116, 35, 215, 82),
      M08: box(149, 229, 98, 98),
      M09: box(100, 360, 204, 142),
      M10: box(272, 562, 116, 78),
    }),
    "Ferris wheel": screen("wheel-lit", {
      W04: box(73, 68, 254, 252),
      W05: box(17, 424, 188, 193),
      W07: box(4, 4, 392, 404),
    }),
    Lift: screen("lift-called"),
    Latches: screen("latches-shut", {
      K02: box(35, 186, 170, 66),
      K03: box(222, 161, 134, 134),
      K04: box(32, 488, 130, 140),
      K05: box(221, 487, 133, 142),
    }),
    "Open latch door": screen("latches-open"),
    Rocket: screen("rocket-pad", {
      R03: box(34, 440, 84, 214),
      R05: box(190, 446, 56, 72),
      R06: box(266, 522, 116, 120),
      R12: box(250, 446, 56, 72),
      R13: box(310, 446, 56, 72),
      R14: box(130, 557, 58, 58),
      R15: box(194, 557, 58, 58),
      R16: box(280, 152, 92, 74),
    }),
    "Rocket ready to launch": screen("rocket-lit"),
    "Rocket in space": screen("rocket-space", { R17: box(235, 350, 150, 66) }),
    "Chain wall": screen("wall-rest", {
      C02: box(14, 545, 58, 108),
      C03: box(120, 62, 230, 98),
      C04: box(127, 182, 180, 62),
      C05: box(72, 284, 106, 84),
      C06: box(286, 292, 102, 92),
      C07: box(76, 400, 232, 86),
      C08: box(314, 402, 76, 76),
      C09: box(190, 530, 112, 38),
      C10: box(84, 501, 88, 88),
      C11: box(300, 562, 88, 92),
    }),
    "Wrecking Yard": screen("yard-rest", {
      Y02: box(19, 298, 92, 94),
      Y03: box(132, 262, 170, 272),
      Y04: box(26, 556, 106, 106),
      Y05: box(147, 556, 106, 106),
      Y06: box(268, 556, 106, 106),
      Y07: box(17, 26, 123, 140),
    }),
    "Phone on its side": screen("sideways"),
    "Unfolded phone": screen("unfolded"),
    "Grown-ups' panel": screen("panel"),
    "Time up": screen("moon"),
    "Checking for updates": screen("panel-checking"),
    "Up to date": screen("panel-current"),
    "Update check failed": screen("panel-unreachable"),
    "Update available": screen("panel-available"),
    "Allow updates": screen("panel-permission"),
    "Download progress": screen("panel-downloading"),
    "Installing an update": screen("panel-installing"),
    "Confirm the update": screen("panel-confirming"),
    "Update failed": screen("panel-failed"),
  },

  captures: {
    S01: view(at("shelf", "layout", "draw"), "door-shut", upright),
    S02: view(at("shelf", "layout", "with_pane"), "sideways", {
      x: 0,
      y: 0,
      width: 1483,
      height: 684,
    }),
    S03: view(at("shelf", "layout", "with_pane"), "unfolded", {
      x: 0,
      y: 0,
      width: 820,
      height: 850,
    }),
    S04: still(at("shelf", "draw", "icon", "slot"), "door-shut", box(10, 697, 378, 150)),
    S05: still([...at("shelf", "draw"), ...at("game", "select")], "door-shut", box(9, 698, 60, 56)),
    S06: still(at("shelf", "draw"), "unfolded", { x: 350, y: 795, width: 24, height: 24 }),
    S07: view(["res/drawable-anydpi-v26/icon.xml", "res/drawable-nodpi/fox.png"], "icon"),

    D01: view(at("door", "draw"), "door-shut", whole),
    D02: clip(at("door", "press", "advance", "draw"), "door-peek", 1.4, 0.3),
    D03: clip(at("door", "grab", "drag", "draw"), "door-bolt", 2.6, 0.5),
    D04: still(at("door", "draw"), "door-shut", box(344, 302, 50, 136)),
    D05: clip(at("door", "drag", "release", "draw"), "door-key", 2.6, 0.5),
    D06: still(at("door", "locked", "draw"), "door-shut", box(100, 443, 32, 32)),
    D07: still(at("door", "press", "draw"), "door-shut", box(192, 490, 154, 84)),
    D08: clip(at("door", "locked", "press", "draw"), "door-rattle", 1.4, 0.3),
    D09: clip(at("door", "drag", "release", "advance", "draw"), "door-swing", 4.6, 0.25),
    D10: still(at("door", "close", "draw"), "door-open", box(155, 42, 198, 548)),

    T01: view(at("railway", "draw"), "train-stopped", whole),
    T02: still(at("railway", "press", "draw"), "train-stopped", box(13, 134, 98, 46)),
    T03: clip(at("railway", "roll", "train"), "train-pass", 5, 0.45),
    T04: still(at("railway", "train"), "train-coaches", box(42, 194, 350, 118)),
    T05: clip(at("railway", "press", "advance", "engine"), "train-whistle", 1.6, 0.35),
    T06: still(at("railway", "draw"), "train-stopped", box(34, 342, 344, 54)),
    T07: clip(at("railway", "drag", "advance", "draw"), "train-barrier", 3.4, 0.45),
    T08: clip(at("railway", "press", "advance", "draw"), "train-bell", 1.6, 0.3),

    M01: view(at("marbles", "draw"), "marbles-waiting", whole),
    M02: still(at("marbles", "press", "draw"), "marbles-waiting", box(28, 560, 228, 76)),
    M03: still(at("marbles", "draw"), "marbles-waiting", box(32, 30, 62, 96)),
    M04: clip(at("marbles", "launch", "draw"), "marbles-dispenser", 2, 0.35),
    M05: still(at("marbles", "press", "toggle_gate", "draw"), "marbles-waiting", box(267, 133, 48, 86)),
    M06: still(at("marbles", "roll", "draw"), "marbles-waiting", box(181, 165, 105, 54)),
    M07: clip([...at("marbles", "launch", "toggle_gate", "roll", "draw"), "src/physics.rs"], "marbles-trip", 5.6, 0.3),
    M08: clip(at("marbles", "pinwheel", "press", "spin_wheel", "draw"), "marbles-pinwheel", 1.8, 0.3),
    M09: clip(at("marbles", "bell", "roll", "ring", "draw"), "marbles-bells", 2.6, 0.35),
    M10: clip(at("marbles", "roll", "draw"), "marbles-catch", 1.8, 0.4),

    W01: view(at("wheel", "draw", "controls"), "wheel-lit", whole),
    W02: still(at("wheel", "sway", "draw"), "wheel-lit", box(156, 84, 84, 82)),
    W03: still(at("wheel", "flip", "controls"), "wheel-lit", box(216, 424, 152, 214)),
    W04: clip(at("wheel", "advance", "draw"), "wheel-bulbs", 1.6, 0.9),
    W05: clip(at("wheel", "rotate", "controls"), "wheel-crank", 3, 0.4),
    W06: still(at("wheel", "strike", "draw"), "wheel-lit", box(174, 10, 50, 48)),
    W07: clip(at("wheel", "advance", "marquee"), "wheel-border", 3, 0.4),
    W08: clip(at("wheel", "advance", "marquee", "draw"), "wheel-party", 3, 0.5),
    W09: clip(at("wheel", "press", "sway", "draw"), "wheel-hop", 1.6, 0.3),

    L01: view(at("lift", "draw"), "lift-called", whole),
    L02: still(at("lift", "travel", "draw"), "lift-called", box(32, 512, 110, 120)),
    L03: still(at("lift", "call", "draw"), "lift-called", box(300, 114, 80, 498)),
    L04: still(at("lift", "height", "draw"), "lift-called", box(50, 24, 74, 72)),
    L05: still(at("lift", "ding", "draw"), "lift-called", box(316, 20, 48, 54)),
    L06: still(at("lift", "passenger", "draw"), "lift-called", box(160, 92, 122, 122)),
    L07: clip(at("lift", "ride", "arrive", "draw"), "lift-ride", 4.6, 0.5),
    L08: clip(at("lift", "arrive", "advance", "passenger"), "lift-swap", 1.4, 0.3),

    K01: view(at("latches", "draw", "cubby"), "latches-shut", whole),
    K02: clip(at("latches", "drag", "cubby"), "latches-hook", 2, 0.4),
    K03: clip(at("latches", "turn", "cubby"), "latches-dial", 2.6, 0.4),
    K04: clip(at("latches", "push", "cubby"), "latches-buttons", 2.8, 0.35),
    K05: clip(at("latches", "slide", "cubby"), "latches-slot", 2.8, 0.4),
    K06: still(at("latches", "cubby"), "latches-open", box(26, 20, 170, 306)),
    K07: clip(at("latches", "shut", "advance", "cubby"), "latches-close", 2, 0.3),
    K08: clip(at("latches", "advance", "draw"), "latches-stars", 2.8, 0.5),

    R01: view(at("rocket", "draw", "controls"), "rocket-pad", whole),
    R02: still(at("rocket", "press", "ship"), "rocket-pad", box(164, 232, 70, 70)),
    R03: clip(at("rocket", "drag", "fly", "controls"), "rocket-throttle", 3, 0.6),
    R04: still(at("rocket", "play", "ship", "controls"), "rocket-lit", box(136, 452, 44, 60)),
    R05: clip(at("rocket", "play", "ship"), "rocket-legs", 2.6, 0.45),
    R06: clip(at("rocket", "press", "controls"), "rocket-guard", 2.6, 0.4),
    R07: still(at("rocket", "press", "controls"), "rocket-lit", box(280, 537, 90, 90)),
    R08: clip(at("rocket", "press", "fly", "ship"), "rocket-launch", 1.8, 0.5),
    R09: clip(at("rocket", "fly", "flight", "ship"), "rocket-loop", 2.6, 0.45),
    R10: clip(at("rocket", "drag", "flight", "ship"), "rocket-steer", 3, 0.35),
    R11: clip(at("rocket", "fly", "ship", "draw"), "rocket-landing", 3.4, 0.6),
    R12: clip([...at("rocket", "play"), ...at("space", "startle", "draw")], "rocket-horn", 1.8, 0.3),
    R13: clip([...at("rocket", "play"), ...at("space", "reach", "arm", "draw")], "rocket-arm", 3.2, 0.4),
    R14: clip(at("space", "fireworks", "lights"), "rocket-fireworks", 2.6, 0.3),
    R15: clip([...at("space", "spill", "drop", "follow", "collide", "lights"), "src/physics.rs"], "rocket-balls", 4, 0.25),
    R16: clip(at("space", "poke", "touch", "draw"), "rocket-saucer", 2, 0.35),
    R17: clip(at("space", "planet", "touch", "sky"), "rocket-planet", 2, 0.3),
    R18: clip(at("space", "twinkle", "lights"), "rocket-twinkle", 2, 0.45),

    C01: view(at("wall", "draw"), "wall-rest", whole),
    C02: clip([...at("wall", "fire", "roll", "draw"), ...at("pinball", "rails"), "src/physics.rs"], "wall-cannon", 2.4, 0.25),
    C03: clip([...at("wall", "thump", "draw"), ...at("pinball", "hit")], "wall-bumpers", 2, 0.3),
    C04: clip([...at("wall", "flip", "draw"), ...at("pinball", "seesaw")], "wall-seesaw", 2.4, 0.35),
    C05: clip([...at("wall", "push_toast", "appliances"), ...at("pinball", "toast", "raise")], "wall-toaster", 2, 0.3),
    C06: clip([...at("wall", "pop_jack", "appliances"), ...at("pinball", "raise")], "wall-box", 2.2, 0.3),
    C07: clip([...at("wall", "topple", "dominoes", "row"), ...at("pinball", "domino", "bell", "strikes_bell"), ...at("physics", "free")], "wall-dominoes", 6.6, 0.18),
    C08: clip(at("wall", "blow", "roll", "row"), "wall-fan", 3, 0.4),
    C09: clip([...at("wall", "open_trap", "roll", "draw"), ...at("pinball", "trap", "enter_return")], "wall-trapdoor", 2, 0.35),
    C10: clip(at("wall", "cheer", "draw"), "wall-window", 1.6, 0.3),
    C11: clip(at("wall", "chorus", "draw"), "wall-star", 5, 0.3),
    C12: clip([...at("wall", "drop", "add", "drag"), ...at("pinball", "drop_point")], "wall-drop", 2.4, 0.4),

    Y01: view(at("yard", "draw"), "yard-rest", whole),
    Y02: clip([...at("yard", "press", "drag", "release", "simulate", "draw"), "src/physics.rs"], "yard-swing", 2.6, 0.7),
    Y03: clip(at("yard", "hit", "drag", "release", "simulate", "draw"), "yard-blocks", 2.8, 0.75),
    Y04: clip(at("yard", "strike", "launch", "collisions", "advance", "draw"), "yard-star", 4.6, 0.55),
    Y05: clip(at("yard", "press", "advance", "draw"), "yard-horn", 1.8, 0.35),
    Y06: clip(at("yard", "rebuild", "next_stack", "advance", "draw"), "yard-stack", 2.8, 1.45),
    Y07: clip(at("yard", "press", "advance", "draw"), "yard-cab", 2, 0.35),

    G01: clip([...at("game", "tick", "pointer"), ...at("shelf", "draw")], "gear", 2, 0.6),
    G02: view(panel("CheckBox toggle(", "void settings() {", "LinearLayout versionRow(", "final class DialogBody"), "panel", {
      x: 24, y: 194, width: 361, height: 552,
    }),
    G03: still(panel("for (int value : new int[]", "times.check("), "panel", {
      x: 44,
      y: 393,
      width: 318,
      height: 198,
    }),
    G04: still(panel(".setNeutralButton(", ".setNegativeButton(", "Start play"), "panel", {
      x: 42,
      y: 677,
      width: 326,
      height: 36,
    }),
    G05: view([...panel("boolean resting() {"), ...at("game", "scene"), ...at("shelf", "background")], "moon", upright),
    G06: still(panel("LinearLayout versionRow("), "panel", {
      x: 43, y: 606, width: 323, height: 46,
    }),
    G07: update("checking", 148),
    G08: update("current", 166),
    G09: update("unreachable", 166),
    G10: update("available", 206),
    G11: update("permission", 186),
    G12: update("downloading", 160),
    G13: update("installing", 166),
    G14: update("confirming", 166),
    G15: update("failed", 166),
    G16: still(panel("CheckBox toggle(", "Object outlines", "void refresh() {"), "panel", {
      x: 46, y: 342, width: 132, height: 38,
    }),
    G17: view([...at("game", "scene"), ...at("door", "draw")], "door-outlined", whole),
  },
};
