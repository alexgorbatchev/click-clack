// How to photograph each entry of site/entries.js. `node refresh.mjs --help` lists the commands.
// Every scene is drawn by Photos.java with the game's own boards, or shows the real panel.

// A box measured from the corner of the toy on an upright screen, like the numbers in src/.
const box = (x, y, width, height) => ({ x: x + 5, y: y + 15.7, width, height });

const background = "#24160e";
const screen = "src/Game.java";
const parts = ["src/Painter.java", "src/Shelf.java"];
const door = ["src/Door.java", "src/Painter.java"];
const train = ["src/Railway.java", "src/Painter.java"];
const marbles = ["src/Marbles.java", "src/Painter.java"];
const wheel = ["src/Switchboard.java", "src/SwitchboardArt.java"];
const lift = ["src/Lift.java", "src/LiftArt.java"];
const latches = ["src/Latches.java", "src/LatchesArt.java"];
const wall = ["src/Wall.java", "src/WallArt.java"];
const sky = ["src/Space.java", "src/RocketArt.java"];
const rocket = ["src/Rocket.java", "src/RocketArt.java"];

const whole = box(0, 0, 400, 676);
const still = (source, scene, target, spotlight = false) => ({
  source,
  scene: `phone/${scene}`,
  target,
  spotlight,
  padding: 10,
  background,
});
const clip = (source, scene, seconds, poster) => ({
  source,
  scene: `phone/${scene}`,
  seconds,
  poster,
  background,
});

export default {
  // The project. `scenes` commands run here and `source` paths start here.
  root: new URL("..", import.meta.url),
  scenes: { phone: ["bash", "glossary/photograph.sh"] },
  scale: 2,
  fps: 20,
  quality: 88,

  captures: {
    S01: still([screen, ...parts], "door-shut"),
    S02: still([screen, ...parts], "sideways"),
    S03: still([screen, ...parts], "unfolded"),
    S04: still(parts, "door-shut", box(6, 685, 388, 180), true),
    S05: still(parts, "door-shut", box(6, 701, 68, 70), true),
    S06: { ...still(parts, "unfolded", { x: 304, y: 789, width: 36, height: 36 }, true) },
    S07: still(["res/drawable-anydpi-v26/icon.xml", "res/drawable-nodpi/fox.png"], "icon"),

    D01: still(door, "door-shut", whole),
    D02: clip(door, "door-peek", 1.4, 0.3),
    D03: clip(door, "door-bolt", 2.6, 0.5),
    D04: still(door, "door-shut", box(324, 282, 76, 188), true),
    D05: clip(door, "door-key", 2.6, 0.5),
    D06: still(door, "door-shut", box(93, 437, 46, 46), true),
    D07: still(door, "door-shut", box(180, 486, 190, 122), true),
    D08: clip(door, "door-rattle", 1.4, 0.3),
    D09: clip(door, "door-swing", 4.6, 0.25),
    D10: still(door, "door-open", box(156, 34, 186, 412), true),

    T01: still(train, "train-stopped", whole),
    T02: still(train, "train-stopped", box(8, 130, 108, 56), true),
    T03: clip(train, "train-pass", 5, 0.45),
    T04: still(train, "train-coaches", box(40, 185, 355, 130), true),
    T05: clip(train, "train-whistle", 1.6, 0.35),
    T06: still(train, "train-stopped", box(30, 338, 362, 64), true),
    T07: clip(train, "train-barrier", 3.4, 0.45),
    T08: clip(train, "train-bell", 1.6, 0.3),

    M01: still(marbles, "marbles-waiting", whole),
    M02: still(marbles, "marbles-waiting", box(20, 555, 242, 78), true),
    M03: still(marbles, "marbles-waiting", box(28, 25, 70, 109), true),
    M04: clip(marbles, "marbles-dispenser", 2, 0.35),
    M05: still(marbles, "marbles-waiting", box(262, 126, 58, 100), true),
    M06: still(marbles, "marbles-waiting", box(164, 152, 122, 64), true),
    M07: clip(marbles, "marbles-trip", 5.6, 0.3),
    M08: clip(marbles, "marbles-pinwheel", 1.8, 0.3),
    M09: clip(marbles, "marbles-bells", 2.6, 0.35),
    M10: clip(marbles, "marbles-catch", 1.8, 0.4),

    W01: still(wheel, "wheel-lit", whole),
    W02: still(wheel, "wheel-lit", box(150, 62, 100, 112), true),
    W03: still(wheel, "wheel-lit", box(210, 416, 176, 234), true),
    W04: clip(wheel, "wheel-bulbs", 1.6, 0.9),
    W05: clip(wheel, "wheel-crank", 3, 0.4),
    W06: still(wheel, "wheel-lit", box(168, 5, 64, 74), true),
    W07: clip(wheel, "wheel-border", 3, 0.4),
    W08: clip(wheel, "wheel-party", 3, 0.5),
    W09: clip(wheel, "wheel-hop", 1.6, 0.3),

    L01: still(lift, "lift-called", whole),
    L02: still(lift, "lift-called", box(25, 496, 124, 142), true),
    L03: still(lift, "lift-called", box(294, 106, 92, 512), true),
    L04: still(lift, "lift-called", box(44, 17, 86, 86), true),
    L05: still(lift, "lift-called", box(308, 9, 64, 72), true),
    L06: still(lift, "lift-called", box(158, 84, 130, 137), true),
    L07: clip(lift, "lift-ride", 4.6, 0.5),
    L08: clip(lift, "lift-swap", 1.4, 0.3),

    K01: still(latches, "latches-shut", whole),
    K02: clip(latches, "latches-hook", 2, 0.4),
    K03: clip(latches, "latches-dial", 2.6, 0.4),
    K04: clip(latches, "latches-buttons", 2.8, 0.35),
    K05: clip(latches, "latches-slot", 2.8, 0.4),
    K06: still([...latches, "src/Hinged.java"], "latches-open", box(20, 12, 180, 322), true),
    K07: clip(latches, "latches-close", 2, 0.3),
    K08: clip(latches, "latches-stars", 2.8, 0.5),

    R01: still(rocket, "rocket-pad", whole),
    R02: still(rocket, "rocket-pad", box(158, 226, 84, 84), true),
    R03: clip(rocket, "rocket-throttle", 3, 0.6),
    R04: still(rocket, "rocket-lit", box(126, 442, 64, 80), true),
    R05: clip(rocket, "rocket-legs", 2.6, 0.45),
    R06: clip(rocket, "rocket-guard", 2.6, 0.4),
    R07: still(rocket, "rocket-lit", box(258, 526, 132, 128), true),
    R08: clip(rocket, "rocket-launch", 1.8, 0.5),
    R09: clip(rocket, "rocket-loop", 2.6, 0.45),
    R10: clip(rocket, "rocket-steer", 3, 0.35),
    R11: clip(rocket, "rocket-landing", 3.4, 0.6),

    R12: clip(rocket, "rocket-horn", 1.8, 0.3),
    R13: clip(sky, "rocket-arm", 3.2, 0.4),
    R14: clip(sky, "rocket-fireworks", 2.6, 0.3),
    R15: clip(sky, "rocket-balls", 4, 0.25),
    R16: clip(sky, "rocket-saucer", 2, 0.35),
    R17: clip(sky, "rocket-planet", 2, 0.3),
    R18: clip(sky, "rocket-twinkle", 2, 0.45),

    C01: still(wall, "wall-rest", whole),
    C02: clip(wall, "wall-cannon", 2.4, 0.25),
    C03: clip(wall, "wall-bumpers", 2, 0.3),
    C04: clip(wall, "wall-seesaw", 2.4, 0.35),
    C05: clip(wall, "wall-toaster", 2, 0.3),
    C06: clip(wall, "wall-box", 2.2, 0.3),
    C07: clip(wall, "wall-dominoes", 4.4, 0.25),
    C08: clip(wall, "wall-fan", 3, 0.4),
    C09: clip(wall, "wall-trapdoor", 2, 0.35),
    C10: clip(wall, "wall-window", 1.6, 0.3),
    C11: clip(wall, "wall-star", 5, 0.3),
    C12: clip(wall, "wall-drop", 2.4, 0.4),

    G01: clip([screen, "src/Painter.java"], "gear", 2, 0.6),
    G02: still(screen, "panel", { x: 22, y: 222, width: 366, height: 446 }),
    G03: still(screen, "panel", { x: 40, y: 396, width: 330, height: 205 }, true),
    G04: still(screen, "panel", { x: 38, y: 616, width: 334, height: 54 }, true),
    G05: still([screen, "src/Painter.java"], "moon"),
  },
};
