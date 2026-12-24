// Codes are permanent. Requests, links and media files all refer to them.
export const title = "Click Clack Glossary";
export const intro =
  "Use a name or code to ask for changes, like “Make D08 shake longer.” Each example lists what you can adjust.";
export const app = { name: "Click Clack", href: "https://github.com/alexgorbatchev/click-clack" };

// The part of the interface each example shows, in board units: a toy is 400 wide and 676 high.
export const size = { width: 320, height: 320 };

// The first letter of each code selects its group.
export const groups = {
  S: "Screen",
  D: "Door",
  T: "Train",
  M: "Marbles",
  W: "Ferris wheel",
  L: "Lift",
  K: "Latches",
  R: "Rocket",
  C: "Chain wall",
  G: "Grown-ups",
};

// Codes of removed entries. Never give one to something else.
export const retired = [];

const entry = (code, name, description, adjustments, keywords, extra) => ({
  code,
  name,
  description,
  adjustments,
  keywords,
  ...extra,
});
const clip = { clip: true };

export const entries = [
  entry(
    "S01",
    "One-toy screen",
    "A phone held upright: one toy on dark wood, with two rows of picture tabs below it.",
    [
      ["Toy size", "How much of the screen the toy fills before the tabs begin."],
      ["Wood", "The colour and grain of the backdrop behind everything."],
    ],
    "layout portrait home main screen background wood backdrop",
  ),
  entry(
    "S02",
    "Sideways screen",
    "A phone turned on its side: two toys in the middle, one for each hand, with the picture tabs in columns at the outer edges.",
    [
      ["Tab columns", "How far the tabs sit from the toys and from the edge."],
      ["Middle gap", "The space between the two toys."],
    ],
    "layout landscape rotated two toys dual side by side",
  ),
  entry(
    "S03",
    "Unfolded screen",
    "An open foldable phone: two toys side by side, each with its own rows of picture tabs underneath.",
    [
      ["Toy size", "How much of each half the toy fills."],
      ["Fold gap", "The space the two toys leave around the fold."],
    ],
    "layout foldable tablet fold two toys dual large",
  ),
  entry(
    "S04",
    "Picture tabs",
    "Eight dark blue buttons, one picture for each toy. Tapping one changes the toy; tapping the toy on the other side swaps the two.",
    [
      ["Size", "How large the buttons are for small fingers."],
      ["Spacing", "The gap between the buttons and between the two rows."],
      ["Order", "Which toy comes first."],
    ],
    "navigation menu switcher icons toy buttons bar",
  ),
  entry(
    "S05",
    "Chosen tab",
    "The picture tab of the toy on screen. It turns from dark blue to yellow.",
    [
      ["Colour", "How strongly the chosen tab stands out."],
      ["Depth", "How far the button sits above the wood."],
    ],
    "selected active current highlighted yellow tab",
  ),
  entry(
    "S06",
    "Spare screw",
    "A small brass screw in the last place of the left tabs when two toys show. The gear is only on the right.",
    [
      ["Size", "How large the screw is."],
      ["Presence", "Whether the place holds a screw, a second gear or bare wood."],
    ],
    "stud bolt empty slot placeholder missing gear",
  ),
  entry(
    "S07",
    "App icon",
    "The fox in a brass porthole that opens the game from the phone's home screen.",
    [
      ["Fox size", "How much of the icon the porthole fills."],
      ["Backdrop", "The teal behind the porthole."],
    ],
    "launcher logo home screen shortcut",
  ),

  entry(
    "D01",
    "Front door",
    "The teal door when shut: porthole on top, then bolt, lock light, key and handle, with brass hinges on the left.",
    [
      ["Door colour", "The teal of the door and its frame."],
      ["Arrangement", "Where the bolt, key and handle sit."],
    ],
    "door toy board closed wooden hinges",
  ),
  entry(
    "D02",
    "Porthole peek",
    "Knocking on the round window makes the animal behind it hop.",
    [
      ["Hop height", "How far the animal jumps."],
      ["Length", "How long it keeps hopping."],
    ],
    "window knock animal fox bounce jump",
    clip,
  ),
  entry(
    "D03",
    "Red bolt",
    "The sliding bolt with a red ball. Slide it left to free the door, or tap it to move it all the way.",
    [
      ["Travel", "How far the ball slides."],
      ["Snap", "How quickly it jumps to the end when let go."],
    ],
    "latch slider lock red knob ball",
    clip,
  ),
  entry(
    "D04",
    "Bolt keeper",
    "The brass bracket on the frame that the bolt slides into.",
    [
      ["Size", "How far it reaches over the edge of the door."],
      ["Finish", "The colour and shine of the brass."],
    ],
    "strike catch bracket holder brass",
  ),
  entry(
    "D05",
    "Blue key",
    "The big key turns sideways to unlock and upright to lock again. Drag it round or tap it.",
    [
      ["Turn speed", "How quickly the key swings round."],
      ["Size", "How large the key is on the door."],
    ],
    "lock unlock turn rotate keyhole",
    clip,
  ),
  entry(
    "D06",
    "Lock light",
    "The little padlock above the key. White means the key is locked, green means it is unlocked.",
    [
      ["Size", "How easy the padlock is to notice."],
      ["Colours", "The locked and unlocked colours."],
    ],
    "padlock indicator status lamp sign",
  ),
  entry(
    "D07",
    "Yellow handle",
    "The thick handle that pulls the door open. It lifts a little while held.",
    [
      ["Size", "How large the grip is."],
      ["Lift", "How far it rises under a finger."],
    ],
    "pull grip knob door handle",
  ),
  entry(
    "D08",
    "Locked rattle",
    "Pulling the handle while the bolt or key is still locked shakes the hardware and leaves the door shut.",
    [
      ["Strength", "How far the parts shake."],
      ["Length", "How long the shaking lasts."],
    ],
    "shake jiggle wobble refuse denied locked",
    clip,
  ),
  entry(
    "D09",
    "Door swing",
    "The unlocked door follows the finger as it turns on its hinges, then falls open or shut when let go.",
    [
      ["Speed", "How quickly the door finishes the swing by itself."],
      ["Opening angle", "How far round the open door comes to rest."],
    ],
    "open close hinge turn animation 3d",
    clip,
  ),
  entry(
    "D10",
    "Open doorway",
    "What the open door shows: an animal resting its paws on the shelf, with brass stars above. Each closing brings another animal.",
    [
      ["Animal size", "How much of the doorway the animal fills."],
      ["Stars", "How many appear and how large they are."],
      ["Order", "Which animal comes next."],
    ],
    "inside surprise reveal fox bunny bear raccoon shelf reward",
  ),

  entry(
    "T01",
    "Train crossing",
    "A night railway behind a level crossing. The blue panel below holds the barrier lever and the bell.",
    [
      ["Scenery", "The sky, stars, moon and hills."],
      ["Split", "How much height the scene takes from the panel."],
    ],
    "railway toy board night locomotive",
  ),
  entry(
    "T02",
    "Signal lights",
    "The red and green lamps under the crossed boards. Tapping them starts or stops the train.",
    [
      ["Glow", "How bright the lit lamp is."],
      ["Lamp size", "How large the two lamps are."],
    ],
    "traffic light stop go red green crossing sign",
  ),
  entry(
    "T03",
    "Passing train",
    "On green the engine and two carriages roll by from right to left, again and again.",
    [
      ["Speed", "How quickly the train crosses the screen."],
      ["Gap", "How long until it comes round again."],
    ],
    "locomotive moving drive loop wheels engine",
    clip,
  ),
  entry(
    "T04",
    "Carriages",
    "The blue and green carriages behind the engine, with the bunny and the bear at the windows.",
    [
      ["Number", "How many carriages follow the engine."],
      ["Passengers", "Who looks out and how large they are."],
    ],
    "coaches wagons cars passengers windows",
  ),
  entry(
    "T05",
    "Whistle",
    "Tapping the engine makes it shiver, brighten its lamp and puff bigger clouds.",
    [
      ["Steam", "How large and how fast the puffs are."],
      ["Shiver", "How much the engine shakes."],
    ],
    "steam smoke toot horn engine locomotive puff",
    clip,
  ),
  entry(
    "T06",
    "Striped barrier",
    "The red and white arm across the track. It can be lifted by hand; the train passes either way.",
    [
      ["Stripes", "Their width and colours."],
      ["Thickness", "How easy the arm is to grab."],
    ],
    "gate boom arm crossing pole",
  ),
  entry(
    "T07",
    "Barrier lever",
    "The yellow lever raises and lowers the striped barrier, which follows a moment later.",
    [
      ["Lag", "How far the barrier trails the lever."],
      ["Lift angle", "How steeply the raised barrier stands."],
    ],
    "handle yellow knob slider raise lower gate",
    clip,
  ),
  entry(
    "T08",
    "Red bell button",
    "The big button sinks when pressed. Its bell swings and two stars pop out beside it.",
    [
      ["Press depth", "How far the button sinks."],
      ["Stars", "Their size and how far they fly."],
    ],
    "ring ding crossing bell push",
    clip,
  ),

  entry(
    "M01",
    "Marble run",
    "A wooden board with ramps that carry marbles from the dispenser past a pinwheel and three bells to the cup.",
    [
      ["Ramps", "Their colours and slopes."],
      ["Wood", "How light the board is behind the marbles."],
    ],
    "toy board balls track slide chute",
  ),
  entry(
    "M02",
    "Colour picker",
    "Four marbles at the bottom choose the colour of the next one. The chosen marble is larger and ringed in pale yellow.",
    [
      ["Ring", "How clearly the chosen colour is marked."],
      ["Spacing", "How far apart the four marbles are."],
    ],
    "color buttons select next palette red blue green yellow",
  ),
  entry(
    "M03",
    "Waiting tube",
    "The small brass-capped tube at the top left. It shows the colours that come next.",
    [
      ["Length", "How many marbles it shows."],
      ["Slide", "How quickly the marbles move down after a drop."],
    ],
    "queue feed hopper magazine preview upcoming",
  ),
  entry(
    "M04",
    "Red dispenser",
    "The button with an arrow drops a marble on the first ramp. The marble on the button shows its colour.",
    [
      ["Press depth", "How far the button sinks."],
      ["Limit", "How many marbles can be on the board at once."],
    ],
    "drop launch release push button arrow",
    clip,
  ),
  entry(
    "M05",
    "Marble gate",
    "The small red stopper at the end of the first ramp. Its knob turns green when the gate is open.",
    [
      ["Swing", "How quickly the gate opens."],
      ["Knob", "Its size and its two colours."],
    ],
    "stopper barrier flap block open close",
  ),
  entry(
    "M06",
    "Marble queue",
    "Marbles that wait in a row behind the closed gate.",
    [
      ["Spacing", "The gap between waiting marbles."],
      ["Marble size", "How large every marble is."],
    ],
    "line waiting balls stacked row",
  ),
  entry(
    "M07",
    "Marble trip",
    "An opened gate lets a marble roll down the ramps, drop from edge to edge and land in the cup.",
    [
      ["Speed", "How fast marbles roll and fall."],
      ["Bounce", "How high they hop after each drop."],
    ],
    "roll fall journey release gravity ball path",
    clip,
  ),
  entry(
    "M08",
    "Pinwheel",
    "The coloured paddles spin when a marble passes or a finger brushes them.",
    [
      ["Spin", "How fast it turns."],
      ["Slowdown", "How soon it comes to rest."],
    ],
    "windmill spinner propeller fan paddles wheel",
    clip,
  ),
  entry(
    "M09",
    "Hanging bells",
    "Three bells on strings, red, blue and green. A passing marble or a sweeping finger rings them, and each one swings and glows.",
    [
      ["Swing", "How far and how long the bells move."],
      ["Glow", "How bright a ringing bell gets."],
    ],
    "chimes ring notes music clapper",
    clip,
  ),
  entry(
    "M10",
    "Cup catch",
    "The blue star cup dips as it catches a marble and throws out a spray of stars.",
    [
      ["Stars", "How many fly out and how high."],
      ["Dip", "How far the cup sinks."],
    ],
    "bucket basket finish goal reward sparkle",
    clip,
  ),

  entry(
    "W01",
    "Ferris wheel",
    "Four animals on a wheel in front of a purple tent. The cream panel below holds the crank and three switches.",
    [
      ["Wheel size", "How much of the tent the wheel fills."],
      ["Tent", "The colours of the rays and stars behind it."],
    ],
    "fairground carnival toy board big wheel",
  ),
  entry(
    "W02",
    "Cabin",
    "A striped tub that hangs from the wheel with one animal in it. It stays upright and sways as the wheel turns.",
    [
      ["Sway", "How far cabins swing when the wheel speeds up or stops."],
      ["Passenger size", "How much of the animal shows."],
    ],
    "car gondola basket seat passenger",
  ),
  entry(
    "W03",
    "Colour switches",
    "Three levers, red, yellow and blue. Each lights its own four bulbs on the rim and a small lamp beside the lever.",
    [
      ["Throw", "How far the lever tips from side to side."],
      ["Lamp glow", "How bright the lamp beside a lever gets."],
    ],
    "toggle lever light on off color",
  ),
  entry(
    "W04",
    "Rim lights",
    "Switching a colour on lights its four bulbs one after another round the wheel.",
    [
      ["Delay", "The pause between one bulb and the next."],
      ["Glow", "How far each bulb's light spreads."],
    ],
    "bulbs lamps chase sequence glow wheel",
    clip,
  ),
  entry(
    "W05",
    "Hand crank",
    "Turning the red knob round drives the toothed wheel, the small gear and the Ferris wheel above.",
    [
      ["Gearing", "How many turns carry the wheel round once."],
      ["Weight", "How much the crank lags behind the finger."],
    ],
    "handle gear cog wind turn rotate",
    clip,
  ),
  entry(
    "W06",
    "Wheel bell",
    "The brass bell above the wheel. It swings as a lit bulb passes under it, and when tapped.",
    [
      ["Swing", "How far each strike moves it."],
      ["Size", "How large it is above the wheel."],
    ],
    "gong ring ding top note",
  ),
  entry(
    "W07",
    "Border lights",
    "Bulbs round the tent light up from the bottom as the wheel gains speed and go out as it slows.",
    [
      ["Climb", "How much speed it takes to fill the border."],
      ["Fade", "How slowly the lights go out."],
    ],
    "marquee frame edge bulbs power meter speed",
    clip,
  ),
  entry(
    "W08",
    "Full-speed party",
    "When every border light is on, the bell rings, stars burst out and all the animals jump.",
    [
      ["Stars", "How many burst out and how far."],
      ["Jump", "How high the animals hop."],
    ],
    "celebration reward burst win complete",
    clip,
  ),
  entry(
    "W09",
    "Cabin hop",
    "Tapping a cabin makes its passenger hop, tips the cabin and gives the wheel a push.",
    [
      ["Hop height", "How far the animal jumps."],
      ["Swing", "How far the cabin tips."],
    ],
    "jump bounce poke passenger tap",
    clip,
  ),

  entry(
    "L01",
    "Lift",
    "A four-storey teal house with an open shaft on the left, a room on each floor and a column of buttons.",
    [
      ["Floors", "The height and colours of the rooms."],
      ["Shaft", "How wide and dark the shaft is."],
    ],
    "elevator toy board building house storeys",
  ),
  entry(
    "L02",
    "Lift cabin",
    "The red cabin on a cable with one animal in it. Drag it up or down by hand, or tap it to open or shut the doors.",
    [
      ["Frame", "Its colour and thickness."],
      ["Light", "How warm it glows inside."],
    ],
    "elevator car box doors cage",
  ),
  entry(
    "L03",
    "Floor buttons",
    "Four round buttons, one colour for each floor. A called floor's button lights up until the lift arrives; here red and blue are lit.",
    [
      ["Glow", "How different a lit button looks from an unlit one."],
      ["Size", "How large the buttons are."],
    ],
    "call elevator push lit queue stops",
  ),
  entry(
    "L04",
    "Floor dial",
    "The round dial on top of the shaft. Its needle points to the dot of the floor the cabin is on.",
    [
      ["Size", "How easy the dial is to read."],
      ["Needle", "Its colour and how far it sweeps."],
    ],
    "gauge pointer indicator meter clock position",
  ),
  entry(
    "L05",
    "Arrival bell",
    "The small brass bell at the top right. It swings and rings when the lift stops at a floor, and when tapped.",
    [
      ["Swing", "How far and how long it moves."],
      ["Size", "How large it is in the corner."],
    ],
    "ding ring gong elevator",
  ),
  entry(
    "L06",
    "Waiting room",
    "The coloured room on each floor where an animal waits. One room is always empty while someone rides.",
    [
      ["Colours", "The back wall of each room."],
      ["Animal size", "How much of the room the animal fills."],
    ],
    "floor passenger balcony storey",
  ),
  entry(
    "L07",
    "Lift ride",
    "The doors shut, the cabin travels to the called floor and slows to a level stop, then the doors open.",
    [
      ["Speed", "How fast the cabin travels."],
      ["Door time", "How quickly the doors open and shut."],
    ],
    "elevator travel move up down",
    clip,
  ),
  entry(
    "L08",
    "Trading places",
    "After a stop, the rider walks out into the room while the animal waiting there walks in.",
    [
      ["Walking speed", "How long the swap takes."],
      ["Bob", "How much the animals bounce as they walk."],
    ],
    "swap exchange get on off board walk",
    clip,
  ),

  entry(
    "K01",
    "Latch doors",
    "Four small doors, red, yellow, green and blue. Each has a round window and its own kind of latch.",
    [
      ["Door colours", "The colour of each door."],
      ["Arrangement", "Which latch goes on which door."],
    ],
    "busy board locks cupboard cubby toy",
  ),
  entry(
    "K02",
    "Yellow hook",
    "The hook on the red door. Lift it off its catch and the door pops ajar; a small nudge drops back.",
    [
      ["Lift", "How far the hook must go before it stays open."],
      ["Drop", "How quickly it falls back."],
    ],
    "latch arm catch lift gate",
    clip,
  ),
  entry(
    "K03",
    "Star dial",
    "The red knob on the yellow door. Turn its pointer to the star, either way round, to open the door.",
    [
      ["Turn", "How far the dial must go."],
      ["Star", "How clearly the goal is marked."],
    ],
    "combination knob rotate safe pointer",
    clip,
  ),
  entry(
    "K04",
    "Three-button lock",
    "Red, yellow and blue buttons on the green door. Each stays down and lit; the door opens once all three are in.",
    [
      ["Press depth", "How far a button stays in."],
      ["Glow", "How bright a pressed button is."],
    ],
    "push code keypad press lights",
    clip,
  ),
  entry(
    "K05",
    "Slot knob",
    "The blue ball on the blue door follows a bent slot up, across and down to the star.",
    [
      ["Path", "The shape and length of the slot."],
      ["Grip", "How closely the ball keeps to the finger."],
    ],
    "maze slider track groove ball",
    clip,
  ),
  entry(
    "K06",
    "Open cupboard",
    "A small door standing open with its animal on the shelf inside.",
    [
      ["Animal size", "How much of the opening the animal fills."],
      ["Opening angle", "How far round the open door rests."],
    ],
    "cubby inside revealed friend fox",
  ),
  entry(
    "K07",
    "Closing latch",
    "A tapped open door swings shut and its latch fastens again by itself with a small shake.",
    [
      ["Speed", "How quickly the door shuts."],
      ["Shake", "How much the latch rattles at the end."],
    ],
    "close lock refasten shut reset",
    clip,
  ),
  entry(
    "K08",
    "Star shower",
    "Opening the fourth door sends stars flying from the middle while all the animals hop.",
    [
      ["Stars", "How many there are and how large."],
      ["Length", "How long the shower lasts."],
    ],
    "celebration reward burst party confetti all open",
    clip,
  ),

  entry(
    "R01",
    "Rocket",
    "A white and red rocket on its launch pad at night, with two visitors in the sky and an orange control panel below.",
    [
      ["Rocket size", "How much of the sky the rocket fills."],
      ["Panel", "The colour of the controls' backing."],
    ],
    "spaceship toy board launch pad space",
  ),
  entry(
    "R02",
    "Pilot window",
    "The brass porthole with the pilot in it. Tapping the rocket makes the pilot hop, and each landing brings a new one.",
    [
      ["Size", "How much of the pilot shows."],
      ["Hop", "How high the pilot jumps."],
    ],
    "porthole passenger fox astronaut animal",
  ),
  entry(
    "R03",
    "Throttle",
    "The red ball in the tall slot. The higher it slides, the higher the rocket flies.",
    [
      ["Response", "How quickly the rocket follows the throttle."],
      ["Travel", "How far the ball slides."],
    ],
    "lever slider thrust height speed accelerator",
    clip,
  ),
  entry(
    "R04",
    "Lights switch",
    "The blue switch with a sun, first in the row. It lights the pilot's window, the tip of the nose and the fins.",
    [
      ["Lit look", "How different the switch looks when it is on."],
      ["Glow", "How bright the rocket's lamps are."],
    ],
    "lamp sun button on off beacon",
  ),
  entry(
    "R05",
    "Legs switch",
    "The green switch folds the landing legs up under the rocket and brings them out again. They also come out by themselves for a landing.",
    [
      ["Fold speed", "How quickly the legs move."],
      ["Fold angle", "How far they tuck in."],
    ],
    "landing gear feet struts button",
    clip,
  ),
  entry(
    "R06",
    "Striped guard",
    "The brass cage over the launch button. The first tap swings it up; a tap on its hinge brings it down.",
    [
      ["Swing", "How quickly the cage opens."],
      ["Stripes", "How strongly it warns."],
    ],
    "cover safety cage flap protect",
    clip,
  ),
  entry(
    "R07",
    "Launch button",
    "The large red button with a rocket on it. It works only while the striped guard is up.",
    [
      ["Size", "How large the button is."],
      ["Press depth", "How far it sinks."],
    ],
    "fire start go blast off red push",
  ),
  entry(
    "R08",
    "Blast-off",
    "The launch button throws the throttle to the top. Dust rolls off the pad and the rocket climbs on a bright flame.",
    [
      ["Dust", "How large and how long the clouds are."],
      ["Flame", "Its length and glow."],
    ],
    "launch take off smoke fire exhaust",
    clip,
  ),
  entry(
    "R09",
    "Space loop",
    "After a button launch the rocket turns one full somersault on its way into space.",
    [
      ["Duration", "How long the turn takes."],
      ["Turns", "How many times the rocket goes round."],
    ],
    "spin roll flip somersault stunt",
    clip,
  ),
  entry(
    "R10",
    "Steering",
    "Dragging across the sky in flight moves the rocket left and right, and it leans into each move while stars stream past.",
    [
      ["Reach", "How far to each side the rocket can go."],
      ["Lean", "How much it tilts."],
      ["Star speed", "How fast the sky streams past."],
    ],
    "drag fly tilt space stars sideways",
    clip,
  ),
  entry(
    "R11",
    "Landing",
    "With the throttle down, the rocket sinks back to the pad, puts its legs out and settles in a puff of dust.",
    [
      ["Descent", "How gently the rocket comes down."],
      ["Dust", "How large the puff on touchdown is."],
    ],
    "touchdown return home pad descend",
    clip,
  ),
  entry(
    "R12",
    "Horn",
    "The yellow button toots. Rings spread from the nose, the pilot hops and both saucers jump.",
    [
      ["Rings", "How far and how fast they spread."],
      ["Jump", "How high everyone hops."],
    ],
    "toot honk beep trumpet sound button",
    clip,
  ),
  entry(
    "R13",
    "Robot arm",
    "The purple button sends a claw out to the nearest saucer, pulls it in, waves it about and throws it back.",
    [
      ["Reach speed", "How quickly the arm goes out."],
      ["Wave", "How long and how far it swings the saucer."],
    ],
    "claw grab catch crane purple button",
    clip,
  ),
  entry(
    "R14",
    "Fireworks",
    "The red button with a burst on it sets off four fireworks in a row, on the ground or in space. They knock balls and saucers about.",
    [
      ["Number", "How many go off for one press."],
      ["Size", "How far the sparks spread."],
    ],
    "explosion burst sparks celebration red button",
    clip,
  ),
  entry(
    "R15",
    "Glowing balls",
    "The blue button spills three glowing balls. They bounce off everything, drift in space and fall on the ground. Tapping one bats it upwards.",
    [
      ["Number", "How many come out, and how many can be out at once."],
      ["Lifetime", "How long they last before they shrink away."],
    ],
    "bounce marbles light glow drop blue button",
    clip,
  ),
  entry(
    "R16",
    "Flying saucers",
    "Two aliens hover near the rocket. A tap spins a saucer round and shakes out a ball.",
    [
      ["Number", "How many visitors there are."],
      ["Spin", "How fast they turn."],
    ],
    "ufo alien visitor spaceship green blue",
    clip,
  ),
  entry(
    "R17",
    "Planets",
    "Three planets drift past in space. Tapping one, or hitting it with a ball, makes it wobble and glow.",
    [
      ["Wobble", "How soft the planets are."],
      ["Pace", "How quickly they pass."],
    ],
    "saturn earth mars moon ring space jelly",
    clip,
  ),
  entry(
    "R18",
    "Sky twinkles",
    "Touching empty sky plays a note and leaves a star. Dragging leaves a trail of them.",
    [
      ["Size", "How large the stars grow."],
      ["Spacing", "How close together the trail is."],
    ],
    "sparkle trail stars finger touch",
    clip,
  ),

  entry(
    "C01",
    "Chain-reaction wall",
    "A pale blue wall of gadgets with a cannon on the left and a star button on the right. Each gadget works when tapped, and rolling balls set them off too.",
    [
      ["Arrangement", "Where each gadget sits."],
      ["Wall colour", "The blue behind the balls."],
    ],
    "busy board pinball rube goldberg contraption machine toy",
  ),
  entry(
    "C02",
    "Cannon",
    "Fires a ball up the side lane and past a one-way flap. Held down, it keeps firing. Balls that reach the bottom roll back to it.",
    [
      ["Power", "How hard shots fly out of the lane."],
      ["Firing rate", "How quickly shots follow each other while it is held."],
      ["Limit", "How many balls can be on the wall at once."],
    ],
    "shoot launch fire plunger flap lane",
    clip,
  ),
  entry(
    "C03",
    "Bumpers",
    "Three round bumpers, each with its own note. They light up and kick balls away.",
    [
      ["Kick", "How hard they throw a ball."],
      ["Glow", "How bright they flash."],
    ],
    "pinball pop mushroom bounce notes",
    clip,
  ),
  entry(
    "C04",
    "Seesaw",
    "The striped plank tips when a ball lands on its raised end or a finger taps it.",
    [
      ["Tilt", "How steeply it leans."],
      ["Length", "How far it reaches."],
    ],
    "plank balance tip lever ramp",
    clip,
  ),
  entry(
    "C05",
    "Toaster",
    "Two smiling slices jump up and throw off any ball on top.",
    [
      ["Jump", "How high the toast flies."],
      ["Throw", "How far it sends a ball."],
    ],
    "toast bread pop kitchen face",
    clip,
  ),
  entry(
    "C06",
    "Toy box",
    "The lid flips and an animal springs out, a different one each time.",
    [
      ["Spring", "How high and how long it bounces."],
      ["Order", "Which animal comes next."],
    ],
    "jack in the box surprise coil boing animal",
    clip,
  ),
  entry(
    "C07",
    "Dominoes",
    "Six dominoes knock each other over and the last one rings the bell. They stand up again by themselves, or at a tap.",
    [
      ["Speed", "How quickly the row falls."],
      ["Pause", "How long they lie before they stand up."],
    ],
    "topple fall row bell chain tiles",
    clip,
  ),
  entry(
    "C08",
    "Fan",
    "Spins for about three seconds and blows balls to the left, back over the dominoes.",
    [
      ["Strength", "How hard it blows."],
      ["Length", "How long it keeps spinning."],
    ],
    "wind blow air propeller gust",
    clip,
  ),
  entry(
    "C09",
    "Trapdoor",
    "Balls collect on two striped flaps. A tap drops them all; so does the fourth ball, or a short wait.",
    [
      ["Count", "How many balls it holds."],
      ["Wait", "How long before it opens by itself."],
    ],
    "hatch drop flaps open pocket",
    clip,
  ),
  entry(
    "C10",
    "Round window",
    "An animal that hops when it is tapped or when the bell rings, and changes each time.",
    [
      ["Hop height", "How far it jumps."],
      ["Size", "How large the window is."],
    ],
    "porthole guest face hop animal",
    clip,
  ),
  entry(
    "C11",
    "Star button",
    "The big red button sets off every gadget, one after the next, with three shots from the cannon.",
    [
      ["Order", "Which gadget goes first."],
      ["Pace", "The pause between one gadget and the next."],
    ],
    "everything start go big red party chaos",
    clip,
  ),
  entry(
    "C12",
    "Ball drop",
    "Touching bare wood drops a ball there, and dragging leaves a row of them.",
    [
      ["Spacing", "How far a finger moves between balls."],
      ["Limit", "How many balls can be out before the oldest vanishes."],
    ],
    "tap empty add ball rain finger",
    clip,
  ),

  entry(
    "G01",
    "Gear hold",
    "The brass gear in the corner turns while held, and a yellow ring fills round it in about two seconds. Then the grown-ups' panel opens.",
    [
      ["Hold time", "How long the gear must be held."],
      ["Ring", "Its colour and thickness."],
    ],
    "settings cog long press parent lock progress",
    clip,
  ),
  entry(
    "G02",
    "Grown-ups' panel",
    "The grey settings window over the darkened toy: sounds, haptic clicks and play time.",
    [
      ["Contents", "Which settings it offers and in what order."],
      ["Style", "Plain system look or the game's wood and brass."],
    ],
    "settings dialog options parent preferences popup modal sound vibration",
  ),
  entry(
    "G03",
    "Play time",
    "The list in the panel that sets how long a session lasts, from 5 minutes to unlimited.",
    [
      ["Choices", "Which lengths are offered."],
      ["Default", "Which one is chosen at first."],
    ],
    "timer limit minutes duration session unlimited",
  ),
  entry(
    "G04",
    "Panel buttons",
    "Exit game closes the app, Cancel leaves everything as it was, and Start play saves the settings and restarts the timer.",
    [
      ["Wording", "What each button says."],
      ["Emphasis", "Which button stands out."],
    ],
    "actions exit quit cancel start ok save",
  ),
  entry(
    "G05",
    "Moon screen",
    "Covers the toys when the play time is over: a crescent moon over quiet night hills. Only the gear still works.",
    [
      ["Moon", "Its size and place in the sky."],
      ["Darkness", "How dim the scene is at bedtime."],
    ],
    "sleep timeout resting night bedtime end time up",
  ),
];

export function matches(entry, query, group = "") {
  if (!entry.code.startsWith(group)) return false;
  const { code, name, description, adjustments, keywords = "" } = entry;
  const text = normalize([code, groups[code[0]], name, description, ...adjustments.flat(), keywords].join(" "));
  return normalize(query)
    .split(/\s+/)
    .every((word) => text.includes(word));
}

function normalize(text) {
  return text.toLowerCase().replaceAll(/[#-]/g, " ").trim();
}
