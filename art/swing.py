"""Views of door hardware as a door swings. Usage: render swing door | latch | <part>...

The camera repeats the projection in src/Hinged.java, and each view fills the rectangle that
Hinged.view() draws it into. Keep WIDEST and VIEWS equal to the values there, and the hinges and
boxes equal to the ones in src/Painter.java and src/LatchesArt.java.
"""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
sys.dont_write_bytecode = True
wanted, sys.argv[1:] = sys.argv[1:], []
big = any(w.startswith('door') for w in wanted)
# Each module sets up its own studio, so one run covers one kind of door.
if big:
    from boards import *

    rig = B.data.objects.new('Rig', None)
    s.collection.objects.link(rig)
    for lamp in s.objects:
        if lamp.type == 'LIGHT':
            lamp.parent = rig
else:
    from games import *

WIDEST, VIEWS = 79, 28
PIN_X, PIN_Z, EYE_X, EYE_Y, DISTANCE, FACE = (27, 60, 200, 338, 3100, 13) if big else (3, 30, 75, 152, 1700, 12)


def bolted():
    """The bolt drawn back, running through its sleeve. Origin on the door face, behind the knob."""
    disc(90, 0, 22, 22, 195, 6, gold, 'x')
    ball(0, 0, 42, 41, red)
    plate(184, 0, 3, 59, 86, 30, 12, 5, bronze)
    disc(184, 0, 22, 35, 58, 6, gold, 'x')
    for k in (-26, 26):
        disc(184 + k, 0, 22, 35.5, 4, 1.7, bright, 'x')


def scaled(func, x, y, z, size):
    """Small parts are drawn a little under the size they are modelled at."""
    old = set(s.objects)
    func()
    B.context.view_layer.update()
    for o in set(s.objects) - old:
        o.matrix_world = Matrix.Translation((x, -y, z)) @ Matrix.Scale(size, 4) @ o.matrix_world


def lifted():
    scaled(lambda: shifted(hook, 0, 0, 0, -135), 0, 0, 0, .9)


def dialled():
    scaled(dialknob, 0, 0, 5, 1)


def pressed():
    for m, x, y in ((coral, -31, -28), (sun, 31, -28), (sky, 0, 26)):
        scaled(press(m, 1), x, y, 4, .86)


def slid():
    disc(0, 0, 5, 17, 10, 3, bronze)
    ball(0, 0, 26, 24, sky)


# Name: model, where its origin sits on the door, and its box as x0, x1, y0, y1, height.
PARTS = {
    'door_bolt': (bolted, 85, 371, (-47, 217, -52, 52, 88)),
    'door_key': (key, 116, 545, (-56, 62, -34, 34, 32)),
    'door_pull': (pull, 269, 521, (-76, 76, -26, 60, 66)),
} if big else {
    'latch_hook': (lifted, 74, 196, (-80, 20, -92, 20, 26)),
    'latch_dial': (dialled, 75, 208, (-46, 46, -46, 46, 38)),
    'latch_press': (pressed, 75, 208, (-56, 56, -53, 51, 20)),
    'latch_slide': (slid, 112, 246, (-26, 26, -26, 26, 51)),
}


def view(name, k):
    build, ox, oy, (x0, x1, y0, y1, high) = PARTS[name]
    a = radians(WIDEST * k / (VIEWS - 1))
    turn, bend = cos(a), sin(a)
    clear()
    build()
    # The door hides whatever sits below its face, without touching the light on the part.
    face = catcher(0)
    face.is_shadow_catcher, face.is_holdout = False, True
    face.visible_diffuse = face.visible_glossy = face.visible_shadow = face.visible_transmission = False

    def flat(x, z):
        return PIN_X + (x - PIN_X) * turn - (z - PIN_Z) * bend

    def grow(x, z):
        return DISTANCE / (DISTANCE - bend * ((x - PIN_X) * bend + (z - PIN_Z) * turn + PIN_Z))

    def across(x, z):
        return EYE_X + (flat(x, z) - EYE_X) * grow(x, z)

    door = (Matrix.Translation((PIN_X, 0, PIN_Z)) @ Matrix.Rotation(-a, 4, 'Y')
            @ Matrix.Translation((ox - PIN_X, -oy, FACE - PIN_Z)))
    B.context.view_layer.update()
    for o in s.objects:
        if o.type in ('MESH', 'CURVE'):
            o.matrix_world = door @ o.matrix_world
    # Light the part as if it turned on the spot, the way its closed picture was lit.
    rig.location = door.translation
    left, right = across(ox + x0, FACE + high), across(ox + x1, FACE)
    g = grow(ox + (x0 + x1) / 2, FACE + high / 2)
    top, bottom = (EYE_Y + (oy + y - EYE_Y) * g for y in (y0, y1))
    w, h = right - left, bottom - top
    cam.sensor_fit = 'HORIZONTAL'
    if k:
        far = DISTANCE / bend
        cam.type = 'PERSP'
        cam.sensor_width = 36
        cam.lens = 36 * far / w
        cam.shift_x = ((left + right) / 2 - EYE_X) / w
        cam.shift_y = (EYE_Y - (top + bottom) / 2) / w
        ob.location = (EYE_X, -EYE_Y, far)
        cam.clip_start, cam.clip_end = far - 900, far + 900
    else:
        cam.type = 'ORTHO'
        cam.ortho_scale = w
        cam.shift_x = cam.shift_y = 0
        ob.location = ((left + right) / 2, -(top + bottom) / 2, 1800)
        cam.clip_start, cam.clip_end = 1, 10000
    # The door rests in the last view, so that one is sharpest.
    px = float(os.getenv('PX', '3' if k == VIEWS - 1 else '2.2'))
    s.render.resolution_x, s.render.resolution_y = round(w * px), round(h * px)
    s.render.filepath = str(output / f'{name}_{k:02}.png')
    B.ops.render.render(write_still=True)


for part in PARTS:
    if part in wanted or part.split('_')[0] in wanted:
        for k in range(VIEWS):
            view(part, k)
