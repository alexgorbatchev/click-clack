// How to photograph each entry of site/entries.js. `node refresh.mjs --help` lists the commands.
// Every scene is drawn by Photos.java with the game's own boards, or shows the real panel.

// A box measured from the corner of the toy on an upright screen, like the numbers in src/.
const box = (x, y, width, height) => ({ x: x + 5, y: y + 15.7, width, height });
const upright = { x: 0, y: 0, width: 409, height: 888 };
const whole = box(0, 0, 400, 676);

const background = "#24160e";
const quality = 88;

// Places in the code of one file: at("Door", "void close()") is src/Door.java#void close().
const at = (name, ...lines) => lines.map((line) => `src/${name}.java#${line}`);
const painter = (...lines) => at("Painter", ...lines);

// A still outlines its part, unless it shows a whole screen or toy.
const still = (source, scene, target) => ({
  source,
  scene: `phone/${scene}`,
  target,
  spotlight: true,
  background,
});
const view = (source, scene, target) => ({ source, scene: `phone/${scene}`, target, padding: 10, background });
const clip = (source, scene, seconds, poster) => ({ source, scene: `phone/${scene}`, seconds, poster, background });

// A screen marks the stills of its scene. `parts` adds the places of entries shown by a clip.
const screen = (scene, parts = {}) => ({ scene: `phone/${scene}`, parts, quality });

export default {
  // The project. `scenes` commands run here and `source` paths start here.
  root: new URL("..", import.meta.url),
  scenes: { phone: ["bash", "glossary/photograph.sh"] },
  scale: 2,
  fps: 20,
  quality,

  // The wood behind every toy, and how every part gets its light and shadow.
  shared: ["src/Pieces.java", ...painter("void background(")],

  screens: {
    "Front door": screen("door-shut", {
      D02: box(76, 41, 247, 249),
      D03: box(48, 304, 281, 134),
      D05: box(53, 483, 126, 123),
      G01: box(294, 793, 52, 53),
    }),
    "Open door": screen("door-open"),
    Train: screen("train-stopped", {
      T05: box(146, 140, 250, 176),
      T07: box(50, 446, 88, 200),
      T08: box(174, 443, 190, 192),
    }),
    "Train on green": screen("train-coaches"),
    Marbles: screen("marbles-waiting", {
      M04: box(116, 35, 215, 82),
      M08: box(129, 218, 138, 138),
      M09: box(98, 384, 208, 124),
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
      C07: box(76, 406, 182, 80),
      C08: box(314, 402, 76, 76),
      C09: box(190, 530, 112, 38),
      C10: box(84, 501, 88, 88),
      C11: box(300, 562, 88, 92),
    }),
    "Phone on its side": screen("sideways"),
    "Unfolded phone": screen("unfolded"),
    "Grown-ups' panel": screen("panel"),
    "Time up": screen("moon"),
  },

  captures: {
    S01: view([...at("Game", "void arrange(int w, int h) {"), "src/Shelf.java"], "door-shut", upright),
    S02: view([...at("Game", "void arrange(int w, int h) {"), "src/Shelf.java"], "sideways", {
      x: 0,
      y: 0,
      width: 1483,
      height: 684,
    }),
    S03: view([...at("Game", "void arrange(int w, int h) {"), "src/Shelf.java"], "unfolded", {
      x: 0,
      y: 0,
      width: 820,
      height: 850,
    }),
    S04: still(
      ["src/Shelf.java", ...painter("for (int i = 0; i < TOYS; i++) {", "private void icon(int toy) {")],
      "door-shut",
      box(10, 697, 378, 150),
    ),
    S05: still(painter("pieces.raised(i == board ? active : idle"), "door-shut", box(9, 698, 60, 56)),
    S06: still(painter("if (!withGear)"), "unfolded", { x: 310, y: 795, width: 24, height: 24 }),
    S07: view(["res/drawable-anydpi-v26/icon.xml", "res/drawable-nodpi/fox.png"], "icon"),

    D01: view(painter("void drawDoor() {"), "door-shut", whole),
    D02: clip(
      [...at("Door", "peek = .65f;", "peek = max("), ...painter("float hop = abs((float) sin(door.peek")],
      "door-peek",
      1.4,
      0.3,
    ),
    D03: clip(
      [
        ...at("Door", "grab(bolt,", "bolt.advance("),
        ...painter("hinged.part(boltrod,", "hinged.ball(boltknob,", "hinged.part(sleeve,"),
      ],
      "door-bolt",
      2.6,
      0.5,
    ),
    D04: still(painter("pieces.raised(keeper,"), "door-shut", box(344, 302, 50, 136)),
    D05: clip(
      [...at("Door", "grab(key,", "key.advance("), ...painter("float turn = 90 *", "hinged.part(key,")],
      "door-key",
      2.6,
      0.5,
    ),
    D06: still(painter("hinged.part(shut ? locked"), "door-shut", box(100, 443, 32, 32)),
    D07: still(painter("hinged.part(pull,"), "door-shut", box(192, 490, 154, 84)),
    D08: clip(
      [...at("Door", "} else if (locked()) {", "boolean locked() {"), ...painter("float jiggle =")],
      "door-rattle",
      1.4,
      0.3,
    ),
    D09: clip(
      ["src/Hinged.java", ...at("Door", "void drag(", "void release(", "swing.advance(")],
      "door-swing",
      4.6,
      0.25,
    ),
    D10: still(
      [...at("Door", "void close() {"), ...painter("if (reveal > 0) {", "pieces.friend(door.friend")],
      "door-open",
      box(166, 42, 168, 396),
    ),

    T01: view(painter("void drawRail() {"), "train-stopped", whole),
    T02: still(
      [
        ...at("Railway", "if (x < 137 && y < 219) {"),
        ...painter("rail.running ? redoff", "rail.running ? go", "rail.running ? greenGlow"),
      ],
      "train-stopped",
      box(13, 134, 98, 46),
    ),
    T03: clip([...at("Railway", "float motor ="), ...painter("void train(float x) {")], "train-pass", 5, 0.45),
    T04: still(painter("for (int j = 0; j < 2; j++) {"), "train-coaches", box(42, 194, 350, 118)),
    T05: clip(
      [
        ...at("Railway", "whistle = .86f;", "whistle = max("),
        ...painter("bob -= rail.whistle", "for (int i = 5; i >= 0; i--) {", "void loco("),
      ],
      "train-whistle",
      1.6,
      0.35,
    ),
    T06: still(painter("pieces.raised(arm,"), "train-stopped", box(34, 342, 344, 54)),
    T07: clip(
      [
        ...at("Railway", "grab(lever,", "arm.target =", "arm.advance("),
        ...painter("float cy = 480", "pieces.draw(lever,", "pieces.raised(knob,"),
      ],
      "train-barrier",
      3.4,
      0.45,
    ),
    T08: clip(
      [...at("Railway", "ring = .86f;"), ...painter("pieces.raised(bellcap,", "if (rail.ring > 0) {")],
      "train-bell",
      1.6,
      0.3,
    ),

    M01: view(painter("void drawRun() {"), "marbles-waiting", whole),
    M02: still(
      [...at("Marbles", "if (y > 550 && x < 263) {"), ...painter("int x = 63 + i * 54;", "if (i == run.nextColor) {")],
      "marbles-waiting",
      box(28, 560, 228, 76),
    ),
    M03: still(
      painter("marble((run.nextColor + i) % 4", "pieces.raised(chute,"),
      "marbles-waiting",
      box(32, 30, 62, 96),
    ),
    M04: clip(
      [...at("Marbles", "void launch() {"), ...painter("pieces.raised(drop,", "marble(run.nextColor, 182")],
      "marbles-dispenser",
      2,
      0.35,
    ),
    M05: still(
      [...at("Marbles", "gate.target = 1 - gate.target;"), ...painter("pieces.raised(gate,", "marble(run.gate.target")],
      "marbles-waiting",
      box(267, 133, 48, 86),
    ),
    M06: still(at("Marbles", "boolean advanceBall("), "marbles-waiting", box(172, 162, 98, 44)),
    M07: clip(
      [...at("Marbles", "static final class Ball {", "boolean advanceBall("), ...painter("for (Marbles.Ball ball")],
      "marbles-trip",
      5.6,
      0.3,
    ),
    M08: clip(
      [...at("Marbles", "spin = 430;", "spin = copySign(max("), ...painter("pieces.raised(paddle,")],
      "marbles-pinwheel",
      1.8,
      0.3,
    ),
    M09: clip(
      [
        ...at("Marbles", "void ring(", "for (int i = 0; i < bells.length; i++) {"),
        ...painter("float x = Marbles.BELL_X[i]", "pieces.raised(clapper,", "pieces.raised(BELLS[i]"),
      ],
      "marbles-bells",
      2.6,
      0.35,
    ),
    M10: clip(
      [...at("Marbles", "cup.speed = 135;"), ...painter("pieces.raised(cup,", "if (run.sparkle > 0) {")],
      "marbles-catch",
      1.8,
      0.4,
    ),

    W01: view(at("SwitchboardArt", "void draw(Canvas canvas) {", "private void wheel() {"), "wheel-lit", whole),
    W02: still(
      [...at("Switchboard", "private void sway("), ...at("SwitchboardArt", "private void cabin(")],
      "wheel-lit",
      box(156, 84, 84, 82),
    ),
    W03: still(
      [...at("Switchboard", "private void flip("), ...at("SwitchboardArt", "private void lever(")],
      "wheel-lit",
      box(216, 424, 152, 214),
    ),
    W04: clip(
      [
        ...at("Switchboard", "if (since[c] >= i / 3"),
        ...at("SwitchboardArt", "private void bulb(", "private void shine("),
      ],
      "wheel-bulbs",
      1.6,
      0.9,
    ),
    W05: clip(
      [...at("Switchboard", "private void rotate("), ...at("SwitchboardArt", "private void crank(")],
      "wheel-crank",
      3,
      0.4,
    ),
    W06: still(
      [...at("Switchboard", "private void strike("), ...at("SwitchboardArt", "private void gong(")],
      "wheel-lit",
      box(174, 10, 50, 48),
    ),
    W07: clip(
      [...at("Switchboard", "power += "), ...at("SwitchboardArt", "private void marquee(")],
      "wheel-border",
      3,
      0.4,
    ),
    W08: clip(at("Switchboard", "if (power > .93f && ready) {"), "wheel-party", 3, 0.5),
    W09: clip(at("Switchboard", "if (car >= 0) {", "hop[i] = max("), "wheel-hop", 1.6, 0.3),

    L01: view(at("LiftArt", "void draw(Canvas c) {"), "lift-called", whole),
    L02: still(
      [...at("Lift", "void release("), ...at("LiftArt", "void draw(Canvas c) {")],
      "lift-called",
      box(32, 512, 110, 120),
    ),
    L03: still(
      [...at("Lift", "void call("), ...at("LiftArt", "void draw(Canvas c) {")],
      "lift-called",
      box(300, 114, 80, 498),
    ),
    L04: still(at("LiftArt", "void draw(Canvas c) {"), "lift-called", box(50, 24, 74, 72)),
    L05: still(
      [...at("Lift", "private void ding("), ...at("LiftArt", "void draw(Canvas c) {")],
      "lift-called",
      box(316, 20, 48, 54),
    ),
    L06: still(at("LiftArt", "void draw(Canvas c) {", "private void friend("), "lift-called", box(160, 92, 122, 122)),
    L07: clip(at("Lift", "private void ride(", "private void travel(", "private void arrive("), "lift-ride", 4.6, 0.5),
    L08: clip(
      [...at("Lift", "if (walk > 0) {"), ...at("LiftArt", "void draw(Canvas c) {", "private void friend(")],
      "lift-swap",
      1.4,
      0.3,
    ),

    K01: view(at("LatchesArt", "void draw(Canvas c) {", "private void cubby("), "latches-shut", whole),
    K02: clip(
      [...at("Latches", "latch[i].advance("), ...at("LatchesArt", "private void hook(")],
      "latches-hook",
      2,
      0.4,
    ),
    K03: clip(
      [...at("Latches", "private void turn("), ...at("LatchesArt", "private void dial(")],
      "latches-dial",
      2.6,
      0.4,
    ),
    K04: clip(
      [...at("Latches", "private void push("), ...at("LatchesArt", "private void button(")],
      "latches-buttons",
      2.8,
      0.35,
    ),
    K05: clip(at("Latches", "private void slide(", "static float slotX(", "static float slotY("), "latches-slot", 2.8, 0.4),
    K06: still(["src/Hinged.java", ...at("LatchesArt", "private void cubby(")], "latches-open", box(26, 20, 170, 306)),
    K07: clip(at("Latches", "private void shut("), "latches-close", 2, 0.3),
    K08: clip(
      [...at("Latches", "if (all && !celebrated) {"), ...at("LatchesArt", "private void party(")],
      "latches-stars",
      2.8,
      0.5,
    ),

    R01: view(at("RocketArt", "void draw(Canvas c) {", "private void ship(Canvas c) {"), "rocket-pad", whole),
    R02: still(at("RocketArt", "private void ship(Canvas c) {"), "rocket-pad", box(164, 232, 70, 70)),
    R03: clip(
      [
        ...at("Rocket", "grab(lever,", "private void fly(", "float y() {"),
        ...at("RocketArt", "float y = 612 -", "pieces.raised(boltknob,"),
      ],
      "rocket-throttle",
      3,
      0.6,
    ),
    R04: still(
      [
        ...at("Rocket", "if (x < 188) {"),
        ...at("RocketArt", "if (toy.lamp) {", "rocker(toy.lamp", "private void rocker("),
      ],
      "rocket-lit",
      box(136, 452, 44, 60),
    ),
    R05: clip(
      [
        ...at("Rocket", "} else if (x < 248) {", "legs.advance("),
        ...at("RocketArt", "for (int side = -1; side <= 1; side += 2) {", "private void rocker("),
      ],
      "rocket-legs",
      2.6,
      0.45,
    ),
    R06: clip(
      [
        ...at("Rocket", "} else if (cover.target == 0", "cover.advance("),
        ...at("RocketArt", "double angle = toRadians(100", "pieces.draw(rk_cover,"),
      ],
      "rocket-guard",
      2.6,
      0.4,
    ),
    R07: still(
      [...at("Rocket", "private void fire() {"), ...at("RocketArt", "pieces.raised(rk_launch,")],
      "rocket-lit",
      box(280, 537, 90, 90),
    ),
    R08: clip(
      [
        ...at("Rocket", "private void fire() {", "private void fly("),
        ...at("RocketArt", "private void dust(", "if (toy.burn > 0) {"),
      ],
      "rocket-launch",
      1.8,
      0.5,
    ),
    R09: clip(at("Rocket", "float roll() {", "if (height > CRUISE) boost"), "rocket-loop", 2.6, 0.45),
    R10: clip(at("Rocket", "void drag(", "steer.advance(", "float roll() {"), "rocket-steer", 3, 0.35),
    R11: clip(
      [...at("Rocket", "private void fly("), ...at("RocketArt", "private void dust(")],
      "rocket-landing",
      3.4,
      0.6,
    ),
    R12: clip(
      [
        ...at("Rocket", "if (button == HORN) {"),
        ...at("Space", "void startle() {"),
        ...at("RocketArt", "if (toy.toot > 0) {", "push(c, Rocket.HORN"),
      ],
      "rocket-horn",
      1.8,
      0.3,
    ),
    R13: clip(
      [
        ...at("Space", "void reach() {", "private void arm(", "private void hold("),
        ...at("RocketArt", "private void arm(", "push(c, Rocket.ARM"),
      ],
      "rocket-arm",
      3.2,
      0.4,
    ),
    R14: clip(
      [
        ...at("Space", "void fireworks() {", "private void blast("),
        ...at("RocketArt", "private void fireworks() {", "push(c, Rocket.BURST"),
      ],
      "rocket-fireworks",
      2.6,
      0.3,
    ),
    R15: clip(
      [
        ...at("Space", "void spill() {", "private void drop(", "private void fly("),
        ...at("RocketArt", "private void balls() {", "push(c, Rocket.BALLS"),
      ],
      "rocket-balls",
      4,
      0.25,
    ),
    R16: clip(
      [
        ...at("Space", "drop(s.x, s.y + 24", "private void poke("),
        ...at("RocketArt", "private void saucers("),
      ],
      "rocket-saucer",
      2,
      0.35,
    ),
    R17: clip(
      [
        ...at("Space", "private void wobble(", "float worldY("),
        ...at("RocketArt", "float y = toy.space.worldY(i)", "pieces.draw(rk_planet", "pieces.draw(i == 0 ? rk_world0"),
      ],
      "rocket-planet",
      2,
      0.3,
    ),
    R18: clip(
      [
        ...at("Space", "void twinkle("),
        ...at("Rocket", "void drag("),
        ...at("RocketArt", "for (Space.Twinkle t"),
      ],
      "rocket-twinkle",
      2,
      0.45,
    ),

    C01: view([...at("Wall", "void press("), ...at("WallArt", "void draw(Canvas c) {")], "wall-rest", whole),
    C02: clip(
      [...at("Wall", "void fire() {", "private Ball add("), ...at("WallArt", "pieces.raised(wl_cannon,")],
      "wall-cannon",
      2.4,
      0.25,
    ),
    C03: clip(
      [...at("Wall", "void thump(", "private void kick("), ...at("WallArt", "private void bumpers(")],
      "wall-bumpers",
      2,
      0.3,
    ),
    C04: clip(
      [
        ...at("Wall", "void flip(", "private void seesaw(", "float angle() {"),
        ...at("WallArt", "pieces.raised(wl_plank,"),
      ],
      "wall-seesaw",
      2.4,
      0.35,
    ),
    C05: clip(
      [...at("Wall", "void pushToast() {", "private void throwUp("), ...at("WallArt", "private void toaster() {")],
      "wall-toaster",
      2,
      0.3,
    ),
    C06: clip(
      [...at("Wall", "void popJack() {", "private void throwUp("), ...at("WallArt", "private void jack(")],
      "wall-box",
      2.2,
      0.3,
    ),
    C07: clip(
      [
        ...at("Wall", "void topple(", "private void dominoes(", "void ring() {"),
        ...at("WallArt", "private void dominoes(", "private void bell("),
      ],
      "wall-dominoes",
      4.4,
      0.25,
    ),
    C08: clip([...at("Wall", "void blow() {", "if (fan > 0 && b.y > 392"), ...at("WallArt", "private void fan(")], "wall-fan", 3, 0.4),
    C09: clip(
      [...at("Wall", "void openTrap() {", "if (waiting >= 4"), ...at("WallArt", "private void trap(")],
      "wall-trapdoor",
      2,
      0.35,
    ),
    C10: clip([...at("Wall", "void cheer() {"), ...at("WallArt", "private void face(")], "wall-window", 1.6, 0.3),
    C11: clip([...at("Wall", "private void wave("), ...at("WallArt", "pieces.raised(wl_star, -41")], "wall-star", 5, 0.3),
    C12: clip(at("Wall", "private void drop(", "void drag(", "private Ball add("), "wall-drop", 2.4, 0.4),

    G01: clip([...at("Game", "float progress ="), ...painter("if (withGear) {")], "gear", 2, 0.6),
    G02: view(at("Game", "void settings() {"), "panel", { x: 24, y: 223, width: 361, height: 443 }),
    G03: still(
      at("Game", "for (int value : new int[]", "times.check("),
      "panel",
      { x: 44, y: 378, width: 318, height: 190 },
    ),
    G04: still(at("Game", ".setNeutralButton(", ".setNegativeButton(", ".setPositiveButton("), "panel", { x: 48, y: 606, width: 316, height: 22 }),
    G05: view([...at("Game", "boolean resting() {"), ...painter("if (asleep) {")], "moon", upright),
  },
};
