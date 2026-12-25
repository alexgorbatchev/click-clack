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
  Y: "Wrecking Yard",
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
      ["Toy size", "The toy takes three quarters of the height; it could shrink to leave room for larger tabs."],
      ["Tabs", "Below the toy; they could sit above it."],
    ],
    "layout portrait home main screen background wood backdrop",
  ),
  entry(
    "S02",
    "Sideways screen",
    "A phone turned on its side: two toys in the middle, one for each hand, with the picture tabs in columns at the outer edges.",
    [
      ["Tab columns", "Each toy has its own two columns at the outer edge; both toys could share one set in the middle."],
      ["Toy size", "The toys fill the height; they could be smaller, with a margin of wood."],
    ],
    "layout landscape rotated two toys dual side by side",
  ),
  entry(
    "S03",
    "Unfolded screen",
    "An open foldable phone: two toys side by side, each with its own rows of picture tabs underneath.",
    [
      ["Tabs", "Each toy has its own rows underneath; both could share one set in the middle."],
      ["Fold gap", "A narrow strip of wood runs along the fold; it could be wider, or the toys could meet there."],
    ],
    "layout foldable tablet fold two toys dual large",
  ),
  entry(
    "S04",
    "Picture tabs",
    "Nine picture buttons, one for each toy. The chosen toy has a gold button. Tapping the toy already on the other side swaps the two. The gear after them belongs to the grown-ups.",
    [
      ["Rows", "Two centred rows; one row of smaller buttons would leave the toy more height."],
      ["Order", "Each picture keeps its place when you switch toys. The toy played most could come first."],
    ],
    "navigation menu switcher icons toy buttons bar",
  ),
  entry(
    "S05",
    "Chosen tab",
    "The picture tab for the toy on screen turns from dark blue to gold.",
    [
      ["Highlight", "Only the colour of the button changes; the chosen tab could also grow or sink in."],
    ],
    "selected active current highlighted gold yellow tab",
  ),
  entry(
    "S06",
    "Spare screw",
    "A small brass screw in the last place of the left tabs when two toys show. The gear is only on the right.",
    [
      ["Filling", "A screw takes the place of the gear; it could be a second gear or bare wood."],
    ],
    "stud bolt empty slot placeholder missing gear",
  ),
  entry(
    "S07",
    "App icon",
    "The fox in a brass porthole that opens the game from the phone's home screen.",
    [
      ["Framing", "The porthole fills the icon from edge to edge; it could be smaller, with more of the teal wood around it."],
    ],
    "launcher logo home screen shortcut",
  ),

  entry(
    "D01",
    "Front door",
    "The teal door when shut: porthole on top, then bolt, lock light, key and handle, with brass hinges on the left.",
    [
      ["Arrangement", "The bolt sits in the middle, with the key and handle below it; the key could sit beside the porthole."],
      ["Hinge side", "The hinges are on the left; they could be on the right."],
    ],
    "door toy board closed wooden hinges",
  ),
  entry(
    "D02",
    "Porthole peek",
    "Knocking on the round window makes the animal behind it hop.",
    [
      ["Movement", "The animal hops up and down in place; it could duck out of sight and come back."],
    ],
    "window knock animal fox bounce jump",
    clip,
  ),
  entry(
    "D03",
    "Red bolt",
    "The sliding bolt with a red ball. Slide it left to free the door, or tap it to move it all the way.",
    [
      ["Direction", "The ball slides sideways; the bolt could stand upright and slide down."],
      ["Tap", "A tap moves it all the way; it could need a full drag."],
    ],
    "latch slider lock red knob ball",
    clip,
  ),
  entry(
    "D04",
    "Bolt keeper",
    "The brass bracket on the frame that the bolt slides into.",
    [
      ["Size", "A tall bracket with two screws; it could be only as high as the rod."],
    ],
    "strike catch bracket holder brass",
  ),
  entry(
    "D05",
    "Blue key",
    "The big key turns sideways to unlock and upright to lock again. Drag it round or tap it.",
    [
      ["Turn", "A quarter turn locks or unlocks; it could take a half turn."],
      ["Tap", "A tap turns it all the way; it could need a drag."],
    ],
    "lock unlock turn rotate keyhole",
    clip,
  ),
  entry(
    "D06",
    "Lock light",
    "The little padlock above the key turns from cream to green when you unlock it.",
    [
      ["Sign", "A small padlock that changes colour; it could be a plain lamp, or as large as the key."],
    ],
    "padlock indicator status lamp sign",
  ),
  entry(
    "D07",
    "Yellow handle",
    "The thick handle that pulls the door open. It lifts a little while held.",
    [
      ["Shape", "A wide bar held at both ends; it could be a round knob."],
    ],
    "pull grip knob door handle",
  ),
  entry(
    "D08",
    "Locked rattle",
    "Pulling the handle while the bolt or key is still locked shakes the hardware and leaves the door shut.",
    [
      ["Reach", "Only the bolt, key and handle shake; the whole door could."],
      ["Length", "One short burst for each pull; it could go on while the finger pulls."],
    ],
    "shake jiggle wobble refuse denied locked",
    clip,
  ),
  entry(
    "D09",
    "Door swing",
    "The unlocked door follows the finger as it turns on its hinges, then falls open or shut when let go.",
    [
      ["Letting go", "The door falls to the nearer end; it could stay where the finger left it."],
      ["Opening angle", "The open door stands almost edge-on; it could swing right out of sight."],
    ],
    "open close hinge turn animation 3d",
    clip,
  ),
  entry(
    "D10",
    "Open doorway",
    "An animal rests its paws on the shelf under brass stars. Tap the double arrow below it or drag the door to the right to close it and change the animal.",
    [
      ["Animal", "It leans on the shelf and fills the width beside the door; it could be smaller, with its whole body showing."],
      ["Order", "A different animal comes after each closing; the same one could stay."],
    ],
    "inside surprise reveal fox bunny bear raccoon shelf reward double arrow close",
  ),

  entry(
    "T01",
    "Train crossing",
    "A night railway behind a level crossing. The blue panel below holds the barrier lever and the bell.",
    [
      ["Split", "The scene takes over half of the height; a lower panel would give the train more sky."],
      ["Panel", "It holds the lever and the bell; the signal lights could move there too."],
    ],
    "railway toy board night locomotive",
  ),
  entry(
    "T02",
    "Signal lights",
    "The red and green lamps under the crossed boards. Tapping them starts or stops the train.",
    [
      ["Tap", "Tapping either lamp switches between stop and go; each lamp could have one job."],
    ],
    "traffic light stop go red green crossing sign",
  ),
  entry(
    "T03",
    "Passing train",
    "On green the engine and two carriages roll by from right to left, again and again.",
    [
      ["Direction", "Right to left; it could run left to right, or change each time."],
      ["Gap", "The next train comes soon after the last carriage; there could be a longer wait."],
    ],
    "locomotive moving drive loop wheels engine",
    clip,
  ),
  entry(
    "T04",
    "Carriages",
    "The blue and green carriages behind the engine, with the bunny and the bear at the windows.",
    [
      ["Number", "Two carriages; there could be three, with the raccoon in the last."],
      ["Passengers", "One animal in each; there could be one at every window."],
    ],
    "coaches wagons cars passengers windows",
  ),
  entry(
    "T05",
    "Whistle",
    "Tapping the engine makes it shiver, brighten its lamp and puff bigger clouds.",
    [
      ["Steam", "The usual puffs grow and rise higher; one large cloud could burst out instead."],
      ["Shiver", "The engine rocks gently; it could jump on its wheels."],
    ],
    "steam smoke toot horn engine locomotive puff",
    clip,
  ),
  entry(
    "T06",
    "Striped barrier",
    "The red and white arm across the track. It can be lifted by hand; the train passes either way.",
    [
      ["Safety", "The train passes whether it is up or down; the train could wait for it."],
      ["Length", "It spans the whole scene; it could reach only halfway."],
    ],
    "gate boom arm crossing pole",
  ),
  entry(
    "T07",
    "Barrier lever",
    "The yellow lever raises and lowers the striped barrier, which follows a moment later.",
    [
      ["Lag", "The barrier trails the lever a little; it could move exactly with it."],
      ["Movement", "The lever slides up and down; it could tip over like a switch."],
    ],
    "handle yellow knob slider raise lower gate",
    clip,
  ),
  entry(
    "T08",
    "Red bell button",
    "The big button sinks when pressed. Its bell swings and two stars pop out beside it.",
    [
      ["Stars", "One pops out on each side; a ring of them could fly all round."],
      ["Place", "It shares the panel with the lever; the bell could hang on the signal post."],
    ],
    "ring ding crossing bell push",
    clip,
  ),

  entry(
    "M01",
    "Marble run",
    "A wooden board with ramps that carry marbles from the dispenser past a pinwheel and three bells to the cup.",
    [
      ["Route", "Marbles pass the pinwheel first and then the bells; the bells could come first."],
      ["Ramps", "Three ramps; a fourth would make the trip longer."],
    ],
    "toy board balls track slide chute",
  ),
  entry(
    "M02",
    "Colour picker",
    "Four marbles at the bottom choose the colour of the next one. The chosen marble is larger and ringed in pale yellow.",
    [
      ["Choice", "One marble in each of the four colours; there could be a surprise marble too."],
      ["Mark", "The chosen marble grows and gets a ring; it could jump up instead."],
    ],
    "color buttons select next palette red blue green yellow",
  ),
  entry(
    "M03",
    "Waiting tube",
    "The small brass-capped tube at the top left. It shows the colours that come next.",
    [
      ["Length", "It shows the next few marbles; it could show only one, or a long row."],
    ],
    "queue feed hopper magazine preview upcoming",
  ),
  entry(
    "M04",
    "Red dispenser",
    "The button with an arrow drops a marble on the first ramp. The marble on the button shows its colour.",
    [
      ["Sign", "The next marble and an arrow; it could show only the marble."],
      ["Limit", "A few marbles fit on the board at once; it could allow only one."],
    ],
    "drop launch release push button arrow",
    clip,
  ),
  entry(
    "M05",
    "Marble gate",
    "The small red stopper at the end of the first ramp. Its knob turns green when the gate is open.",
    [
      ["Movement", "The stopper swings aside on its knob; it could drop out of the way."],
      ["Staying open", "It stays open until it is tapped again; it could close behind each marble."],
    ],
    "stopper barrier flap block open close",
  ),
  entry(
    "M06",
    "Marble queue",
    "Marbles roll into each other and come to rest against the closed gate. Closing it halfway through a run holds back the rest of the queue.",
    [
      ["Spacing", "Waiting marbles touch. A dispenser with separate slots could keep them apart."],
    ],
    "line waiting balls stacked row",
  ),
  entry(
    "M07",
    "Marble trip",
    "When the gate swings up, the marble rolls down three ramps. Curved guides turn it at each drop before it lands in the cup.",
    [
      ["Bounce", "Marbles hop a little after each drop; they could bounce high, or land without a hop."],
      ["Order", "They roll one behind the other; they could overtake."],
    ],
    "roll fall journey release gravity ball path",
    clip,
  ),
  entry(
    "M08",
    "Pinwheel",
    "A rolling marble pushes the coloured paddles round. The wheel can lift a little to let the marble through. A finger can spin it either way.",
    [
      ["Slowdown", "It spins on and slows to a stop within a second or so; it could keep turning much longer."],
    ],
    "windmill spinner propeller fan paddles wheel",
    clip,
  ),
  entry(
    "M09",
    "Hanging bells",
    "Each marble knocks the clappers under the red, blue and green bells. Each bell swings and lights up as it sounds. A finger can play them too.",
    [
      ["Number", "Three bells; five could play a longer tune."],
      ["Light", "Only the bell that rings glows; all three could answer together."],
    ],
    "chimes ring notes music clapper",
    clip,
  ),
  entry(
    "M10",
    "Cup catch",
    "The blue star cup dips as it catches a marble and throws out a spray of stars.",
    [
      ["Stars", "A few fly up in a fan; there could be one large star."],
      ["Cup", "It dips and comes back; it could tip over and empty itself."],
    ],
    "bucket basket finish goal reward sparkle",
    clip,
  ),

  entry(
    "W01",
    "Ferris wheel",
    "Four animals on a wheel in front of a purple tent. The cream panel below holds the crank and three switches.",
    [
      ["Cabins", "Four, one for each animal; there could be six, with two empty."],
      ["Split", "The wheel takes over half of the height; a lower panel would let it grow."],
    ],
    "fairground carnival toy board big wheel",
  ),
  entry(
    "W02",
    "Cabin",
    "A striped tub that hangs from the wheel with one animal in it. It stays upright and sways as the wheel turns.",
    [
      ["Sway", "The cabin swings and settles after each move; it could hang quite still."],
      ["Passengers", "One animal in each cabin; two could ride together."],
    ],
    "car gondola basket seat passenger",
  ),
  entry(
    "W03",
    "Colour switches",
    "Three levers, red, yellow and blue. Each lights its own four bulbs on the rim and a small lamp beside the lever.",
    [
      ["Lights", "Each lever lights four bulbs spread round the rim; it could light one whole quarter."],
    ],
    "toggle lever light on off color",
  ),
  entry(
    "W04",
    "Rim lights",
    "Switching a colour on lights its four bulbs one after another round the wheel.",
    [
      ["Order", "The bulbs come on one after another; all four could light at once."],
    ],
    "bulbs lamps chase sequence glow wheel",
    clip,
  ),
  entry(
    "W05",
    "Hand crank",
    "Turning the red knob round drives the toothed wheel, the small gear and the Ferris wheel above.",
    [
      ["Gearing", "The wheel turns more slowly than the crank; it could keep pace with it."],
      ["Letting go", "The wheel rolls on and slows down; it could stop with the finger."],
    ],
    "handle gear cog wind turn rotate",
    clip,
  ),
  entry(
    "W06",
    "Wheel bell",
    "The brass bell above the wheel. It swings as a lit bulb passes under it, and when tapped.",
    [
      ["Trigger", "Only lit bulbs ring it; every passing cabin could ring it too."],
    ],
    "gong ring ding top note",
  ),
  entry(
    "W07",
    "Border lights",
    "Bulbs round the tent light up from the bottom as the wheel gains speed and go out as it slows.",
    [
      ["Direction", "The bulbs climb both sides at once; they could run round the border one way."],
    ],
    "marquee frame edge bulbs power meter speed",
    clip,
  ),
  entry(
    "W08",
    "Full-speed party",
    "When every border light is on, the bell rings, stars burst out and all the animals jump.",
    [
      ["Jump", "All the animals jump together; they could jump one after another."],
      ["Trigger", "It starts as soon as the border is full; the wheel could have to hold its speed for a moment."],
    ],
    "celebration reward burst win complete",
    clip,
  ),
  entry(
    "W09",
    "Cabin hop",
    "Tapping a cabin makes its passenger hop, tips the cabin and gives the wheel a push.",
    [
      ["Push", "The tap also nudges the wheel; it could move only the cabin."],
    ],
    "jump bounce poke passenger tap",
    clip,
  ),

  entry(
    "L01",
    "Lift",
    "A four-storey teal house with an open shaft on the left, a room on each floor and a column of buttons.",
    [
      ["Floors", "Four; three would leave taller rooms."],
      ["Buttons", "A column on the right, level with the floors; they could ride inside the cabin."],
    ],
    "elevator toy board building house storeys",
  ),
  entry(
    "L02",
    "Lift cabin",
    "The red and brass cabin hangs from a cable and carries one animal. Drag it up or down by hand, or tap it to open or shut the doors.",
    [
      ["Riders", "One animal at a time; two could ride together."],
      ["Doors", "A tap opens and shuts them; they could move only at a floor."],
    ],
    "elevator car box doors cage",
  ),
  entry(
    "L03",
    "Floor buttons",
    "Four round buttons, one colour for each floor. A called floor's button lights up until the lift arrives; here red and blue are lit.",
    [
      ["Signs", "A colour for each floor; they could show a number or the animal that waits there."],
    ],
    "call elevator push lit queue stops",
  ),
  entry(
    "L04",
    "Floor dial",
    "The round dial on top of the shaft. Its needle points to the dot of the floor the cabin is on.",
    [
      ["Form", "A round dial with a needle; it could be a column of small lamps."],
    ],
    "gauge pointer indicator meter clock position",
  ),
  entry(
    "L05",
    "Arrival bell",
    "The small brass bell at the top right. It swings and rings when the lift stops at a floor, and when tapped.",
    [
      ["Ringing", "Once at each stop; it could also ring for every floor on the way."],
    ],
    "ding ring gong elevator",
  ),
  entry(
    "L06",
    "Waiting room",
    "The coloured room on each floor where an animal waits. One room is always empty while someone rides.",
    [
      ["Empty room", "One room is always empty; a fifth animal could fill it."],
    ],
    "floor passenger balcony storey",
  ),
  entry(
    "L07",
    "Lift ride",
    "The doors shut, the cabin travels to the called floor and slows to a level stop, then the doors open.",
    [
      ["Doors", "They shut before the ride and open after it; they could stay open all the way."],
      ["Speed", "The cabin starts and stops gently; it could be brisker."],
    ],
    "elevator travel move up down",
    clip,
  ),
  entry(
    "L08",
    "Trading places",
    "After a stop, the rider walks out into the room while the animal waiting there walks in.",
    [
      ["Order", "Both animals walk at the same time; the rider could get off first."],
    ],
    "swap exchange get on off board walk",
    clip,
  ),

  entry(
    "K01",
    "Latch doors",
    "Four small doors, red, yellow, green and blue. Each has a round window and its own kind of latch.",
    [
      ["Doors", "Four, two beside two; there could be six smaller ones."],
      ["Windows", "Every door shows who is inside; the windows could be closed to keep a surprise."],
    ],
    "busy board locks cupboard cubby toy",
  ),
  entry(
    "K02",
    "Yellow hook",
    "The hook on the red door. Lift it off its catch and the door pops ajar; a small nudge drops back.",
    [
      ["Letting go", "Below the top the hook drops back; it could stay where the finger left it."],
    ],
    "latch arm catch lift gate",
    clip,
  ),
  entry(
    "K03",
    "Star dial",
    "The red knob on the yellow door. Turn its pointer to the star, either way round, to open the door.",
    [
      ["Goal", "The star is opposite the starting point; it could be only a quarter turn away."],
    ],
    "combination knob rotate safe pointer",
    clip,
  ),
  entry(
    "K04",
    "Three-button lock",
    "Red, yellow and blue buttons on the green door. Each stays down and lit; the door opens once all three are in.",
    [
      ["Order", "The buttons work in any order; they could ask for one order, with lights to show it."],
    ],
    "push code keypad press lights",
    clip,
  ),
  entry(
    "K05",
    "Slot knob",
    "The blue ball on the blue door follows a bent slot up, across and down to the star.",
    [
      ["Path", "Up, across and down; it could be a straight slot or a zigzag."],
    ],
    "maze slider track groove ball",
    clip,
  ),
  entry(
    "K06",
    "Open cupboard",
    "A small door standing open with an animal on the shelf above a gold star.",
    [
      ["Contents", "One animal sits alone. A small toy could sit beside it."],
      ["Opening angle", "The open door stands almost edge-on; it could fold right back."],
    ],
    "cubby inside revealed friend fox",
  ),
  entry(
    "K07",
    "Closing latch",
    "A tapped open door swings shut and its latch fastens again by itself with a small shake.",
    [
      ["Fastening", "The latch locks itself; the child could have to lock it."],
    ],
    "close lock refasten shut reset",
    clip,
  ),
  entry(
    "K08",
    "Star shower",
    "Opening the fourth door sends stars flying from the middle while all the animals hop.",
    [
      ["Direction", "The stars fly out from the middle; they could rain down from the top."],
      ["Afterwards", "The doors stay open; they could shut for another round."],
    ],
    "celebration reward burst party confetti all open",
    clip,
  ),

  entry(
    "R01",
    "Rocket",
    "A white and red rocket on its launch pad at night, with two visitors in the sky and an orange control panel below.",
    [
      ["Rocket size", "It takes over half the height of the sky; a smaller one would leave more room to steer."],
      ["Panel", "The controls fill the lower part; a lower panel would show more sky."],
    ],
    "spaceship toy board launch pad space",
  ),
  entry(
    "R02",
    "Pilot window",
    "The brass porthole with the pilot in it. Tapping the rocket makes the pilot hop, and each landing brings a new one.",
    [
      ["Pilots", "A new one after each landing; the same pilot could stay until tapped away."],
      ["Size", "The window is as wide as the body; a small one would make the pilot tiny."],
    ],
    "porthole passenger fox astronaut animal",
  ),
  entry(
    "R03",
    "Throttle",
    "The red ball in the tall slot. The higher it slides, the higher the rocket flies.",
    [
      ["Letting go", "The ball stays where it is left and the rocket keeps its height; both could sink back."],
    ],
    "lever slider thrust height speed accelerator",
    clip,
  ),
  entry(
    "R04",
    "Lights switch",
    "The blue switch with a sun, first in the row. It lights the pilot's window, the tip of the nose and the fins.",
    [
      ["Lamps", "One switch lights them all; each could have its own."],
    ],
    "lamp sun button on off beacon",
  ),
  entry(
    "R05",
    "Legs switch",
    "The green switch folds the landing legs up under the rocket and brings them out again. They also come out by themselves for a landing.",
    [
      ["Landing", "The legs come out by themselves; the rocket could wait for the switch."],
    ],
    "landing gear feet struts button",
    clip,
  ),
  entry(
    "R06",
    "Striped guard",
    "The brass cage over the launch button. The first tap swings it up; a tap on its hinge brings it down.",
    [
      ["Steps", "The first tap only lifts the guard; it could lift it and launch at once."],
    ],
    "cover safety cage flap protect",
    clip,
  ),
  entry(
    "R07",
    "Launch button",
    "The large red button with a rocket on it. It works only while the striped guard is up.",
    [
      ["Start", "It launches as soon as it is pressed; it could count down first."],
    ],
    "fire start go blast off red push",
  ),
  entry(
    "R08",
    "Blast-off",
    "The launch button throws the throttle to the top. Dust rolls off the pad and the rocket climbs on a bright flame.",
    [
      ["Start", "The rocket lifts off at once; it could shake on the pad for a moment."],
      ["Dust", "Clouds roll to both sides and fade; they could cover the whole pad."],
    ],
    "launch take off smoke fire exhaust",
    clip,
  ),
  entry(
    "R09",
    "Space loop",
    "After a button launch the rocket turns one full somersault on its way into space.",
    [
      ["Turns", "One somersault; there could be two."],
      ["Trigger", "Only the launch button brings it; a quick swipe in space could too."],
    ],
    "spin roll flip somersault stunt",
    clip,
  ),
  entry(
    "R10",
    "Steering",
    "Dragging across the sky in flight moves the rocket left and right, and it leans into each move while stars stream past.",
    [
      ["Reach", "The rocket stays inside the picture; it could leave on one side and come back on the other."],
      ["Lean", "It tips into each move; it could stay upright."],
    ],
    "drag fly tilt space stars sideways",
    clip,
  ),
  entry(
    "R11",
    "Landing",
    "With the throttle down, the rocket sinks back to the pad, puts its legs out and settles in a puff of dust.",
    [
      ["Touchdown", "It settles in one puff of dust; it could bounce first."],
    ],
    "touchdown return home pad descend",
    clip,
  ),
  entry(
    "R12",
    "Horn",
    "The yellow button toots. Rings spread from the nose, the pilot hops and both saucers jump.",
    [
      ["Reaction", "The saucers only hop; they could toot back."],
    ],
    "toot honk beep trumpet sound button",
    clip,
  ),
  entry(
    "R13",
    "Robot arm",
    "The purple button sends a claw out to the nearest saucer, pulls it in, waves it about and throws it back.",
    [
      ["Target", "Always the nearest saucer; it could also catch a glowing ball."],
      ["Ending", "It throws the saucer back; it could set it down gently."],
    ],
    "claw grab catch crane purple button",
    clip,
  ),
  entry(
    "R14",
    "Fireworks",
    "The red button with a burst on it sets off four fireworks in a row, on the ground or in space. They knock balls and saucers about.",
    [
      ["Number", "Four for each press; there could be one large one."],
      ["Place", "They burst at random spots; they could rise from the ground first."],
    ],
    "explosion burst sparks celebration red button",
    clip,
  ),
  entry(
    "R15",
    "Glowing balls",
    "The blue button spills three glowing balls. They bounce off each other, the rocket and its moving feet, the saucers and the planets. They fall near the ground and drift in space. Tapping one bats it upwards.",
    [
      ["Number", "Three for each press; there could be one."],
      ["Lifetime", "They fade away after a while; they could stay until they are tapped."],
    ],
    "bounce marbles light glow drop blue button",
    clip,
  ),
  entry(
    "R16",
    "Flying saucers",
    "Two aliens hover near the rocket. A tap spins a saucer round and shakes out a ball.",
    [
      ["Number", "Two saucers; there could be one, or a whole row."],
      ["Gift", "A tap shakes out a ball; the alien could wave instead."],
    ],
    "ufo alien visitor spaceship green blue",
    clip,
  ),
  entry(
    "R17",
    "Planets",
    "Three planets drift past in space. Tapping one, or hitting it with a ball, makes it wobble and glow.",
    [
      ["Answer", "A tapped planet wobbles; it could spin or change its face."],
    ],
    "saturn earth mars moon ring space jelly",
    clip,
  ),
  entry(
    "R18",
    "Sky twinkles",
    "Touching empty sky plays a note and leaves a star. Dragging leaves a trail of them.",
    [
      ["Trail", "Stars follow the finger and soon fade; they could stay and form a picture."],
    ],
    "sparkle trail stars finger touch",
    clip,
  ),

  entry(
    "C01",
    "Chain-reaction wall",
    "A pale blue wall of gadgets with a cannon on the left and a star button on the right. Each gadget works when tapped, and rolling balls set them off too.",
    [
      ["Arrangement", "The bumpers are at the top and the cannon at the bottom left; the bumpers could be lower, where balls land more often."],
      ["Lane", "It runs up the left side; it could be on the right."],
    ],
    "busy board pinball rube goldberg contraption machine toy",
  ),
  entry(
    "C02",
    "Cannon",
    "Fires a ball up the side lane and past a one-way flap. Held down, it keeps firing. Balls that reach the bottom roll back to it.",
    [
      ["Firing", "Each tap sends one ball; it could load several and fire them together."],
      ["Aim", "Always straight up the lane; the barrel could turn."],
    ],
    "shoot launch fire plunger flap lane",
    clip,
  ),
  entry(
    "C03",
    "Bumpers",
    "Three round bumpers, each with its own note. They light up and kick balls away.",
    [
      ["Number", "Three; there could be five, for a longer tune."],
      ["Kick", "They throw balls off hard; a softer kick would keep balls near them."],
    ],
    "pinball pop mushroom bounce notes",
    clip,
  ),
  entry(
    "C04",
    "Seesaw",
    "The striped plank tips when a ball lands on its raised end or a finger taps it.",
    [
      ["Ends", "Bare on both sides; a small bucket on one end could hold balls."],
    ],
    "plank balance tip lever ramp",
    clip,
  ),
  entry(
    "C05",
    "Toaster",
    "Two smiling slices jump up and throw off any ball on top.",
    [
      ["Timing", "Both slices jump together; they could take turns."],
    ],
    "toast bread pop kitchen face",
    clip,
  ),
  entry(
    "C06",
    "Toy box",
    "The lid flips up and an animal springs out, a different one each time. The lid can knock a ball into the air.",
    [
      ["Guest", "A different animal each time; it could be the one from the round window."],
    ],
    "jack in the box surprise coil boing animal",
    clip,
  ),
  entry(
    "C07",
    "Dominoes",
    "Tap a domino to tip it into its neighbour. The last tile strikes the brass bell and swings it aside. The row stands up by itself or at a tap. Tap again to start another run.",
    [
      ["Number", "Six; a longer row would take longer to fall."],
      ["Standing up", "They rise by themselves after a pause; they could wait for a tap."],
    ],
    "topple fall row bell chain tiles",
    clip,
  ),
  entry(
    "C08",
    "Fan",
    "Spins for about three seconds and blows balls to the left, back over the dominoes.",
    [
      ["Direction", "It blows to the left; it could turn from side to side."],
    ],
    "wind blow air propeller gust",
    clip,
  ),
  entry(
    "C09",
    "Trapdoor",
    "Balls collect on two striped flaps. A tap, a fourth ball or a short wait opens the flaps. The balls roll back to the cannon behind the closing doors.",
    [
      ["Trigger", "A tap, a full pocket or a wait opens it; it could open for every ball."],
    ],
    "hatch drop flaps open pocket",
    clip,
  ),
  entry(
    "C10",
    "Round window",
    "An animal that hops when it is tapped or when the bell rings, and changes each time.",
    [
      ["Answer", "The animal hops for a tap and for the bell; it could also follow the balls with its eyes."],
    ],
    "porthole guest face hop animal",
    clip,
  ),
  entry(
    "C11",
    "Star button",
    "The big red button sets off every gadget, one after the next, with three shots from the cannon.",
    [
      ["Order", "The gadgets go off one after another; all could go off at once."],
    ],
    "everything start go big red party chaos",
    clip,
  ),
  entry(
    "C12",
    "Ball drop",
    "Touching bare wood drops a ball there, and dragging leaves a row of them.",
    [
      ["Limit", "The oldest ball vanishes when the wall is full; new ones could stop coming instead."],
      ["Spacing", "A drag leaves balls well apart; they could pour out in a stream."],
    ],
    "tap empty add ball rain finger",
    clip,
  ),

  entry(
    "Y01",
    "Wrecking Yard",
    "A bear in a yellow crane swings a heavy ball at a tower of wooden blocks. The blocks tumble and a new tower builds itself after a short pause.",
    [
      ["Backdrop", "Hills and rooftops sit behind the crane. The crane could work by the sea."],
      ["Towers", "Three shapes take turns. The same tower could come back each time."],
    ],
    "construction crane demolition city knock down building tower bear",
  ),
  entry(
    "Y02",
    "Wrecking ball",
    "Tap the ball, chain or sky for a swing. Drag to steer the ball, then let go and watch it swing back. Blocks bounce off the chain too.",
    [["Reach", "The chain hangs from a fixed pulley. The pulley could slide along the beam."]],
    "weight swing chain pulley drag sky pendulum steer",
    clip,
  ),
  entry(
    "Y03",
    "Wooden blocks",
    "Tap a block to make it jump. Drag one out of the tower or flick it into the others. The block under your finger glows gold.",
    [
      ["Stamps", "Each colour has its own shape. The blocks could carry animal faces."],
      ["Bounce", "The blocks bounce and spin on landing. They could settle sooner."],
    ],
    "shapes cubes throw stack pickup toss jump diamond star circle triangle",
    clip,
  ),
  entry(
    "Y04",
    "Swing button",
    "Tap the red star to swing the ball. Stars fly from a hard hit. Tap again for another swing or wait for the next tower.",
    [["Return", "The crane pulls the ball back after each swing. It could swing freely for longer."]],
    "red go strike hit crash smash impact sparkle automatic rebuild",
    clip,
  ),
  entry(
    "Y05",
    "Horn button",
    "The yellow button sounds the horn. The bear bobs up and the red light flashes without disturbing the tower.",
    [["Sound", "Each tap gives one toot. Holding the button could give a longer blast."]],
    "yellow speaker honk toot trumpet",
    clip,
  ),
  entry(
    "Y06",
    "Rebuild button",
    "Tap the blue blocks to bring up the next tower straight away. The ball winds in and the new blocks grow into place.",
    [["Timing", "All the blocks appear together. They could pop up one row at a time."]],
    "blue new stack restack tower reset again repeat",
    clip,
  ),
  entry(
    "Y07",
    "Crane driver",
    "Tap the bear in the hard hat or the red light on the crane to get a honk and a hop.",
    [["Light", "The beacon flashes when the horn sounds or the ball strikes. It could spin instead."]],
    "bear hard hat helmet cabin cab beacon light lamp flash",
    clip,
  ),

  entry(
    "G01",
    "Gear hold",
    "The brass gear in the corner turns while held, and a yellow ring fills round it in about two seconds. Then the grown-ups' panel opens.",
    [
      ["Safety", "One finger held for about two seconds; it could need two fingers, or a longer hold."],
    ],
    "settings cog long press parent lock progress",
    clip,
  ),
  entry(
    "G02",
    "Grown-ups' panel",
    "The grey window over the darkened toy holds the sound, haptic and object outline switches, play time, version and update check.",
    [
      ["Look", "A plain system window; it could have the wood and brass of the game."],
      ["Contents", "The version sits below play time. It could sit next to the heading."],
    ],
    "settings dialog options parent preferences popup modal sound vibration",
  ),
  entry(
    "G03",
    "Play time",
    "The list in the panel that sets how long a session lasts, from 5 minutes to unlimited.",
    [
      ["Choices", "Three lengths and unlimited; there could be a half hour too."],
    ],
    "timer limit minutes duration session unlimited",
  ),
  entry(
    "G04",
    "Panel buttons",
    "Exit game closes the app, Cancel discards changes to play settings and Start play saves them and restarts the timer. The buttons stack on narrow phones.",
    [
      ["Order", "Exit game stands apart on the left; it could be the last button."],
    ],
    "actions exit quit cancel start ok save",
  ),
  entry(
    "G05",
    "Moon screen",
    "Covers the toys when the play time is over: a crescent moon over quiet night hills. Only the gear still works.",
    [
      ["Scene", "A moon over hills; one of the animals could be asleep there."],
      ["Warning", "The scene appears at once; the light could fade for the last minute."],
    ],
    "sleep timeout resting night bedtime end time up",
  ),
  entry(
    "G06",
    "Check for updates",
    "The installed version and a button below the play times. Tap the button to check for a newer release without applying any play settings.",
    [["Layout", "The button moves below the version when the two no longer fit side by side."]],
    "version release download settings parent manual update",
  ),
  entry(
    "G07",
    "Checking for updates",
    "A small window says that Click Clack is checking. Close takes you back to the grown-ups' panel.",
    [["Feedback", "The message could include a spinning progress indicator."]],
    "update check wait checking loading",
  ),
  entry(
    "G08",
    "Up to date",
    "The check found no newer version for this device. Close returns to settings.",
    [["Message", "It could repeat the installed version from the settings panel."]],
    "update current latest installed version",
  ),
  entry(
    "G09",
    "Update check failed",
    "Click Clack couldn't get release information. Try again repeats the check. Close lets you return to offline play.",
    [["Help", "The message could give more detail about the connection."]],
    "update check offline connection error retry unreachable",
  ),
  entry(
    "G10",
    "Update available",
    "The new version, download size and release notes appear above Not now and Update. Long notes scroll. The picture shows an example release.",
    [["Release notes", "The list could have more space between changes."]],
    "update release available download size changes notes new version offer",
  ),
  entry(
    "G11",
    "Allow updates",
    "Open settings takes you to Android's permission for Click Clack to install updates. Allow it and come back to start the download. Not now returns to the panel.",
    [["Directions", "The message could show the symbol for the Android switch."]],
    "update permission allow install unknown apps source system settings",
  ),
  entry(
    "G12",
    "Download progress",
    "A teal bar fills as the update arrives. The percentage and total size sit above it. Cancel download stops the transfer.",
    [["Amount", "It could also show the number of megabytes already downloaded."]],
    "update download progress bar percent cancel stop",
  ),
  entry(
    "G13",
    "Installing an update",
    "A message warns that the game will close to finish installing. Close hides the message and leaves the installation running.",
    [["Timing", "The warning could also appear before the download starts."]],
    "update install close restart reopen",
  ),
  entry(
    "G14",
    "Confirm the update",
    "Some phones ask you to confirm the installation in Android. If the system prompt doesn't appear, Ask again brings it back.",
    [["Prompt", "The button could say Show Android prompt."]],
    "update system android confirm installer ask again",
  ),
  entry(
    "G15",
    "Update failed",
    "The message explains why the download or installation failed. Try again repeats the attempt. This example shows a damaged download.",
    [["Help", "The button could describe the next step for each kind of failure."]],
    "update failure damaged storage blocked network incompatible retry error",
  ),
  entry(
    "G16",
    "Object outlines",
    "This switch starts off. Tick it and tap Start play to draw light blue lines around the toy parts. The game remembers the choice when you open it again.",
    [["Scope", "One switch covers all nine toys, including both toys on an unfolded phone. Each toy could have its own switch."]],
    "settings parent checkbox edges contours contrast depth 3D",
  ),
  entry(
    "G17",
    "Outlined toy parts",
    "As the door swings, the lines follow the edges of the bolt, handle and panel. The lines stop where another part hides them. The picture buttons stay as they were.",
    [["Stroke", "Light blue stands out against wood and shadows. Wider lines would be easier to see on small screens but cover more detail."]],
    "object outlines light blue silhouette edges contrast depth 3D door hinges",
  ),
];
