"""Parts for the lift, the four latches and the rocket. Usage: render games <piece>... | all"""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
sys.dont_write_bytecode = True
from kit import *

ivory = mat('Ivory enamel', 'F6E8CC', .02, .3, .4, .16)
shade = mat('Ivory edge', 'D8BE93', .03, .4, .2, .25)
coral = mat('Coral', 'E8432C', .03, .3, .35, .28)
sky = mat('Sky enamel', '1C7FCC', .04, .3, .35, .3)
sun = mat('Sun enamel', 'FFB51C', .03, .32, .32, .28)
leaf = mat('Leaf enamel', '3FA546', .02, .31, .3, .28)
midnight = mat('Midnight', '16213F', .05, .42, .2, .4)
indigo = mat('Indigo', '2B3C78', .05, .36, .25, .36)
steel = mat('Steel', 'A9B4C2', .8, .3, .2, .2)
violet = mat('Violet enamel', '6E3FB0', .04, .32, .32, .28)
glasslit = mat('Lit lens', 'FFD25A', 0, .25, .3, .05, emission=1.1)
HUES = {'red': coral, 'sun': sun, 'sky': sky, 'leaf': leaf}
WALLS = [mat('Wall' + n, c, 0, .55, .05, .3) for n, c in
         (('a', '8E3A33'), ('b', 'A77A2A'), ('c', '2F5F8F'), ('d', '3B7147'))]
BOARD = (0, 0, 400, 676)


def hole(o, x, y, w, h, r):
    return cut(o, plate(x, y, 0, w, h, 400, r, 0, None))


def corners(xs, ys, z, r=8):
    for x in xs:
        for y in ys:
            bolt(x, y, z, r, 35)


# Lift ------------------------------------------------------------------------------------
FLOORS = (152, 292, 432, 572)
SHAFT = 87
ROOM = 220
BUTTON = 340


def liftback():
    plate(200, 338, -60, 380, 660, 12, 24, 4, midnight)
    plate(SHAFT, 366, -48, 130, 580, 12, 10, 3, umber)
    for x in (SHAFT - 42, SHAFT + 42):
        plate(x, 366, -38, 9, 574, 12, 3, 2, bronze)
        plate(x, 366, -31, 4, 574, 8, 2, 1.4, gold)
    for y in range(120, 660, 47):
        plate(SHAFT, y, -40, 104, 8, 8, 3, 2, bronze)
    for y, m in zip(FLOORS, WALLS):
        plate(ROOM, y, -48, 124, 124, 12, 10, 2, m)
        for i in range(5):
            plate(ROOM - 48 + 24 * i, y - 14, -40, 13, 82, 4, 3, 1.5, m)
        plate(ROOM, y + 27, -38, 124, 5, 8, 2, 1.6, gold)


def liftfront():
    face = plate(200, 338, -8, 398, 674, 34, 36, 9, turq)
    hole(face, SHAFT, 364, 122, 574, 18)
    for y in FLOORS:
        hole(face, ROOM, y, 114, 112, 22)
    rim(200, 338, 10, 384, 660, 30, 5, 4, 1.5, gold)
    rim(SHAFT, 364, 8, 134, 586, 24, 14, 7, 3, bronze)
    rim(SHAFT, 364, 14, 131, 583, 23, 5, 3.5, 1.5, bright)
    for y, m in zip(FLOORS, HUES.values()):
        rim(ROOM, y, 9, 128, 126, 29, 14, 8, 4, m)
        rim(ROOM, y, 16, 121, 119, 26, 4, 3, 1.2, bright)
        # Window sill the animals lean on.
        plate(ROOM, y + 59, 15, 136, 15, 22, 6, 4, wood)
        plate(ROOM, y + 55, 24, 128, 5, 5, 2, 1.6, pine)
        disc(BUTTON, y, 9, 48, 14, 4, bronze)
        disc(BUTTON, y, 16, 45, 9, 3, gold)
        disc(BUTTON, y, 20, 40, 5, 2, midnight)
        bar(289, y, 10, 296, y, 9, 8, 2.6, gold)
    # Floor dial over the shaft, with one jewel for each stop.
    disc(SHAFT, 60, 12, 42, 14, 4, bronze)
    disc(SHAFT, 60, 19, 39, 10, 3, ivory)
    ring(SHAFT, 60, 24, 39, 4, 5, 1.6, gold)
    for i, m in enumerate(reversed(list(HUES.values()))):
        a = radians(-150 + 40 * i)
        ball(SHAFT + 27 * cos(a), 60 + 27 * sin(a), 25, 4.8, m, .6)
    # Marquee plate with a roof line of beads.
    plate(214, 50, 12, 150, 48, 14, 17, 5, bronze)
    plate(214, 48, 18, 146, 44, 12, 16, 4, coral)
    for i in range(3):
        star(172 + 42 * i, 48, 26, 14 if i == 1 else 11, bright)
    corners((18, 382), (18, 658), 12, 6)


def liftcabin():
    plate(0, 0, 0, 104, 116, 8, 8, 2, cream)
    for i in range(6):
        plate(-42 + 17 * i, 0, 5, 14, 112, 4, 2, 1.4, pine)
    plate(0, 25, 9, 102, 6, 6, 3, 2, gold)


def liftframe():
    body = plate(0, 0, 10, 118, 126, 22, 14, 5, red)
    hole(body, 0, 2, 96, 102, 9)
    rim(0, 2, 22, 102, 108, 12, 5, 3.5, 1.5, bright)
    plate(0, 57, 20, 112, 11, 16, 4, 3, gold)
    plate(0, -57, 18, 118, 10, 16, 4, 3, gold)
    ring(0, -66, 6, 8, 3.4, 7, 1.6, bright)
    for x in (-52, 52):
        bolt(x, -57, 27, 3.4)
        bolt(x, 57, 29, 3.4)


def liftdoor():
    face = plate(0, 0, 0, 48, 102, 9, 3, 2.4, sun)
    cut(face, plate(0, -14, 0, 28, 52, 60, 13, 0, None))
    rim(0, -14, 5, 33, 57, 16, 4, 3.2, 1.3, bright)
    plate(0, 32, 5, 30, 17, 5, 5, 2, coral)
    plate(0, 32, 8, 24, 11, 3, 3, 1.2, gold)


def liftbutton(m, lit):
    def build():
        disc(0, 0, 0, 37, 16, 5, m)
        ring(0, 0, 9, 34, 3, 4, 1.4, m)
        disc(0, 0, 9, 21, 5, 2, bronze)
        ball(0, 0, 9, 18, glasslit if lit else ivory, .42)
    return build


def needle():
    shape(0, 0, 4, [(-3.8, 4), (-1, -30), (1, -30), (3.8, 4)], 5, 1.2, red)
    disc(0, 0, 6, 8, 8, 2.4, gold)


def cable():
    plate(0, 0, 0, 6, 60, 6, 3, 2.4, steel)


# Latches ---------------------------------------------------------------------------------
# Leaves are 150 x 304, each beside a 42-unit post that takes its bolt.
LEFT = (22, 214)
TOP = (20, 352)
W, H = 150, 304


def cubbyframe():
    plate(200, 338, -58, 390, 666, 12, 30, 4, umber)
    for x in LEFT:
        for y in TOP:
            plate(x + W / 2, y + H / 2, -48, W, H, 8, 10, 3, chestnut)
            for i in range(5):
                plate(x + 17 + 29 * i, y + H / 2, -43, 26, H - 8, 5, 3, 1.6, brown)
            # Shelf for whoever lives here.
            plate(x + W / 2, y + 231, -30, W, 15, 30, 4, 3, walnut)
            plate(x + W / 2, y + 227, -14, W, 7, 6, 3, 2, wood)
            plate(x + W / 2, y + 268, -40, 84, 34, 8, 12, 3, midnight)
            twist(star(x + W / 2, y + 268, -32, 13, bright), 0)
    face = plate(200, 338, -8, 398, 674, 34, 36, 9, indigo)
    for x in LEFT:
        for y in TOP:
            hole(face, x + W / 2, y + H / 2, W + 6, H + 6, 17)
            rim(x + W / 2, y + H / 2, 8, W + 16, H + 16, 22, 5, 4, 1.7, gold)
    rim(200, 338, 10, 388, 664, 31, 4, 3, 1.4, bright)
    corners((14, 386), (14, 662), 9, 5)


def slot(r):
    """Outline of the knob's path up, across and down, r to either side."""
    def arc(x, y, start, end):
        return [(x + r * cos(radians(start + (end - start) * i / 24)),
                 y + r * sin(radians(start + (end - start) * i / 24))) for i in range(25)]
    return (arc(38, 246, 0, 180) + arc(38, 170, 180, 270) + arc(112, 170, 270, 360) + arc(112, 246, 0, 180)
            + [(112 - r, 170 + r), (38 + r, 170 + r)])


def cubbyleaf(m, kind):
    def build():
        face = plate(75, 152, 0, W, H, 18, 14, 5, m)
        cut(face, disc(75, 70, 0, 43, 90, 0, None))
        ring(75, 70, 10, 55, 12, 13, 4, bronze)
        ring(75, 70, 15, 53, 9, 11, 3, gold)
        ring(75, 70, 20, 54, 3, 4, 1.4, bright)
        for i in range(6):
            a = radians(60 * i + 30)
            bolt(75 + 49 * cos(a), 70 + 49 * sin(a), 21, 3.6)
        if kind == 'hook':
            plate(68, 196, 12, 104, 54, 9, 17, 3.5, bronze)
            plate(68, 195, 16, 100, 50, 8, 16, 3, gold)
            star(75, 262, 13, 17, bright)
        if kind == 'dial':
            disc(75, 208, 12, 67, 10, 4, bronze)
            disc(75, 208, 17, 64, 8, 3, ivory)
            ring(75, 208, 21, 64, 4, 4, 1.4, gold)
            for i in range(12):
                a = radians(30 * i - 90)
                if i == 0:
                    star(75, 208 - 54, 24, 8.5, coral)
                else:
                    disc(75 + 54 * cos(a), 208 + 54 * sin(a), 22, 2.8 if i % 3 else 4.4, 3, 1, bronze)
        if kind == 'buttons':
            plate(75, 208, 12, 134, 142, 9, 24, 4, bronze)
            plate(75, 207, 16, 130, 138, 8, 23, 3, midnight)
            rim(75, 207, 21, 122, 130, 20, 3, 2.4, 1, gold)
            for x, y in ((44, 180), (106, 180), (75, 234)):
                disc(x, y, 20, 28, 7, 2.6, gold)
                disc(x, y, 23, 25, 4, 1.5, ink)
        if kind == 'maze':
            plate(75, 208, 12, 134, 142, 9, 24, 4, bronze)
            plate(75, 207, 16, 130, 138, 8, 23, 3, ivory)
            shape(0, 0, 20, slot(17), 5, 2, bronze)
            shape(0, 0, 23.5, slot(12.5), 4, 1.2, ink)
            star(112, 266, 21, 7, coral)
    return build


def cubbyhinge():
    plate(-5, 0, 6, 13, 52, 8, 4, 2.4, gold)
    disc(3, 0, 13, 6, 56, 2, bronze, 'y')
    for y in (-18, 0, 18):
        disc(3, y, 13.6, 6.6, 16, 1.6, gold, 'y')


def hook():
    """Lies along +x from its pivot."""
    wire(0, 0, 8, [(0, 0, 0), (50, 0, 0), (96, 0, 0), (111, 4, 0), (113, 17, 0), (104, 24, 0)], 7.5, yellow)
    ball(104, 24, 8, 9.5, yellow)
    disc(0, 0, 4, 20, 14, 4, bronze)
    disc(0, 0, 12, 17, 9, 3, gold)
    bolt(0, 0, 17, 9, 35)


def eye():
    plate(0, 0, 3, 27, 54, 10, 9, 3, bronze)
    plate(0, 0, 8, 24, 51, 7, 8, 2.4, gold)
    for y in (-18, 18):
        bolt(0, y, 12, 4.6, 35)
    ring(0, 0, 14, 13, 5, 12, 2.4, bright)


def strike():
    plate(0, 0, 3, 27, 54, 10, 9, 3, bronze)
    plate(0, 0, 8, 24, 51, 7, 8, 2.4, gold)
    disc(0, 0, 13, 13, 28, 3, gold, 'x')
    for y in (-20, 20):
        bolt(0, y, 12, 4, 35)


def tongue():
    disc(0, 0, 0, 9, 50, 3, steel, 'x')
    disc(22, 0, 0, 10, 5, 2, bright, 'x')


def dialknob():
    pts = []
    for i in range(72):
        a = radians(5 * i)
        rad = 41 + 2.4 * cos(12 * a)
        pts.append((rad * cos(a), rad * sin(a)))
    slab(0, 0, 4, pts, 18, 5, coral)
    disc(0, 0, 12, 30, 9, 3, red)
    plate(0, 0, 20, 17, 74, 18, 8, 5, ivory)
    shape(0, 0, 28.4, [(0, -34), (7, -21), (-7, -21)], 3, 1, coral)
    disc(0, 0, 28, 6, 5, 2, gold)


def press(m, lit):
    def build():
        disc(0, 0, 0, 26, 18, 5, m)
        ball(0, 0, 7, 17, glasslit if lit else m, .5)
        ring(0, 0, 9, 19, 2.4, 4, 1.2, bright)
    return build


def slider():
    disc(0, 0, 0, 17, 10, 3, bronze)
    ball(0, 0, 18, 24, sky)


# Rocket ----------------------------------------------------------------------------------
def rocketframe():
    rim(200, 338, -7, 398, 674, 33, 25, 10, 4, coral)
    rim(200, 338, 5, 383, 660, 28, 10, 4, 1.8, gold)


def ship():
    """Centred on the cabin window; 124 wide, 214 tall with the nose at -92."""
    for side in (-1, 1):
        shape(0, 0, -6, [(side * 30, 42), (side * 60, 82), (side * 60, 112), (side * 27, 96)], 16, 5, coral)
        shape(0, 0, 4, [(side * 35, 56), (side * 54, 84), (side * 54, 99), (side * 34, 89)], 5, 1.6, red)
    prof = [(-92, 2), (-84, 11), (-66, 24), (-44, 35), (-16, 42), (14, 44), (46, 41), (76, 34), (94, 28)]
    def turned(rows, m):
        verts, faces, n = [], [], 96
        for y, r in rows:
            for i in range(n):
                a = 2 * pi * i / n
                verts.append((r * cos(a), -y, r * sin(a) * .8))
        for j in range(len(rows) - 1):
            for i in range(n):
                faces.append((j * n + i, j * n + (i + 1) % n, (j + 1) * n + (i + 1) % n, (j + 1) * n + i))
        faces.append(tuple(range(n)))
        faces.append(tuple(reversed(range((len(rows) - 1) * n, len(rows) * n))))
        o = mesh(0, 0, 0, verts, faces, 0, m)
        B.context.view_layer.objects.active = o
        o.select_set(True)
        B.ops.object.mode_set(mode='EDIT')
        B.ops.mesh.select_all(action='SELECT')
        B.ops.mesh.normals_make_consistent(inside=False)
        B.ops.object.mode_set(mode='OBJECT')
        return o
    def smooth(a, b):
        rows = []
        for k in range(41):
            y = a + (b - a) * k / 40
            for (y0, r0), (y1, r1) in zip(prof, prof[1:]):
                if y0 <= y <= y1:
                    rows.append((y, r0 + (r1 - r0) * (y - y0) / (y1 - y0)))
                    break
        return rows
    nose = turned(smooth(-92, -46), coral)
    body = turned(smooth(-46, 94), ivory)
    cut(body, disc(0, 0, 0, 31, 300, 0, None))
    for y, r in ((-46, 35.5), (60, 39)):
        turned([(y - 3, r), (y - 2, r + 1.8), (y + 2, r + 1.8), (y + 3, r)], gold)
    turned([(72, 35.6), (76, 36), (90, 30), (91, 29)], sun)
    ring(0, 0, 32, 39, 9, 14, 4, bronze)
    ring(0, 0, 38, 37, 6, 10, 3, gold)
    ring(0, 0, 43, 38, 2.4, 4, 1.2, bright)
    for i in range(8):
        a = radians(45 * i + 22)
        bolt(34 * cos(a), 34 * sin(a), 42, 2.8)
    ball(0, -94, 0, 6, bright)
    disc(0, 98, 0, 24, 11, 3, charcoal, 'y')
    disc(0, 105, 0, 27, 5, 2, bronze, 'y')
    shape(0, 0, 28, [(-5, 66), (5, 66), (7, 110), (0, 116), (-7, 110)], 12, 3, coral)


charcoal = mat('Gunmetal', '323440', .5, .31, .2, .23)


def leg():
    """Folds about its top end; drawn pointing down and out to the right."""
    bar(0, 0, 0, 30, 42, 9, 9, 3, steel)
    bar(2, 14, -3, 22, 24, 5, 6, 2, bronze)
    plate(33, 46, 2, 26, 9, 14, 4, 3, coral)
    disc(0, 0, 4, 8, 8, 2.4, gold)


def flame():
    hot = mat('Flame', 'FF7A10', 0, .5, 0, .02, emission=1.5)
    mid = mat('Flame mid', 'FFB51E', 0, .5, 0, .02, emission=1.9)
    core = mat('Flame core', 'FFF3B0', 0, .5, 0, .02, emission=2.4)
    def drop(w, h, z, m):
        pts = [(w * sin(pi * min(1, t * 1.7) ** .8) if t < .3 else w * (1 - ((t - .3) / .7) ** 1.7) * 1., h * t)
               for t in [i / 30 for i in range(31)]]
        pts = [(max(.4, w * (sin(pi * (t ** .55)) ** .9 if 0 < t < 1 else 0)), h * t) for t in [i / 40 for i in range(41)]]
        shape(0, 0, z, [(x, y) for x, y in pts] + [(-x, y) for x, y in reversed(pts)], 8, 3, m)
    drop(24, 100, 0, hot)
    drop(16, 72, 8, mid)
    drop(9, 44, 16, core)


def pad():
    plate(200, 24, 0, 250, 20, 30, 7, 4, charcoal)
    plate(200, 17, 10, 238, 9, 22, 4, 3, steel)
    for i in range(9):
        shape(96 + 26 * i, 27, 16, [(-8, 6), (2, -6), (11, -6), (1, 6)], 3, .8, sun)
    for x in (106, 294):
        plate(x, 46, -4, 22, 34, 20, 4, 3, bronze)


def panel():
    plate(200, 546, -10, 397, 255, 29, 32, 10, black)
    plate(200, 543, 1, 394, 250, 21, 32, 7, sun)
    plate(200, 542, 6, 386, 242, 21, 28, 6, orange)
    rim(200, 543, 17, 378, 234, 26, 4, 3, 1.2, gold)
    corners((26, 374), (440, 645), 17, 8)
    # Throttle slot with rising marks.
    plate(76, 543, 18, 72, 204, 12, 32, 5, bronze)
    plate(76, 542, 22, 66, 198, 10, 30, 4, midnight)
    plate(76, 542, 27, 24, 166, 5, 12, 2, ink)
    for i in range(6):
        y = 612 - 28 * i
        for s in (-1, 1):
            plate(76 + s * 23, y, 27, 6 + 1.4 * i, 5, 3, 2, 1, (leaf, leaf, sun, sun, coral, coral)[i])
    # Two rocker bays and two buttons in a row, then two more buttons and the guarded one.
    for x in (158, 218, 278, 338):
        plate(x, 482, 18, 56, 72, 11, 16, 5, bronze)
        plate(x, 482, 22, 52, 68, 9, 15, 4, midnight)
    for x in (159, 223):
        disc(x, 586, 18, 29.5, 11, 4, bronze)
        disc(x, 586, 22, 27.5, 9, 3, midnight)
    disc(324, 586, 17, 54, 13, 4, bronze)
    disc(324, 586, 24, 51, 10, 3, midnight)


def push(m, art, round=False):
    """A button that springs back up."""
    def build():
        if round:
            disc(0, 0, 0, 27, 14, 5, m)
        else:
            plate(0, 0, 0, 50, 62, 14, 11, 5, m)
        z = 9
        if art == 'horn':
            shape(-3, -2, z, [(-14, -5), (-4, -5), (13, -16), (13, 16), (-4, 5), (-14, 5)], 7, 2.4, ivory)
            ball(-15, -2, z, 6.5, coral, .7)
        if art == 'arm':
            wire(0, 0, z, [(0, 22, 0), (0, 4, 0)], 3.6, ivory)
            for s in (-1, 1):
                wire(0, 0, z, [(0, 4, 0), (s * 14, -5, 0), (s * 7, -21, 0)], 3.6, ivory)
            ball(0, 4, z, 6, sun, .7)
        if art == 'burst':
            for i in range(8):
                a = radians(45 * i)
                k = (ivory, sun)[i % 2]
                bar(8 * cos(a), 8 * sin(a), z, 16 * cos(a), 16 * sin(a), 4, 4, 1.6, k)
                ball(20.5 * cos(a), 20.5 * sin(a), z, 2.4, k, .7)
            star(0, 0, z, 6, ivory)
        if art == 'balls':
            for x, y, k in ((-9, 6, coral), (9, 6, sun), (0, -9, leaf)):
                ball(x, y, z, 8.6, k, .8)
    return build


def saucer(m, skin):
    """A flying saucer with someone looking out of it."""
    def build():
        ball(0, -14, -2, 21, skin, .8)
        for s in (-1, 1):
            ball(s * 8, -17, 13, 6.4, ivory, .5)
            ball(s * 7, -16.4, 16.4, 3.2, ink, .5)
            wire(0, 0, 0, [(s * 7, -31, 0), (s * 12, -40, 0)], 1.7, skin)
            ball(s * 12.6, -41, 0, 4, sun)
        wire(0, -9, 19, [(-5, 0, 0), (0, 3.4, 0), (5, 0, 0)], 1.4, ink)
        o = ball(0, 10, 0, 46, m, .8)
        o.scale.y = .34
        o = ball(0, 5, 3, 33, chrome, .8)
        o.scale.y = .3
        for i in range(5):
            ball(-32 + 16 * i, 14, 36.8 * sqrt(.93 - ((-32 + 16 * i) / 46) ** 2), 4, glasslit, .7)
    return build


chrome = mat('Hull', 'C9D2DA', .7, .28, .2, .12)


def world(m, spots, patches):
    def build():
        ball(0, 0, 0, 30, m)
        for x, y, r in patches:
            ball(x, y, sqrt(max(0, 900 - x * x - y * y)) - r * .55, r, spots, .7)
    return build


def claw():
    """Reaches towards +x."""
    disc(0, 0, 0, 9, 14, 4, coral)
    disc(0, 0, 8, 5, 5, 2, gold)
    for s in (-1, 1):
        wire(0, 0, 2, [(2, 0, 0), (16, s * 15, 0), (32, s * 13, 0), (40, s * 4, 0)], 4, sun)


def reach():
    plate(0, 0, 0, 80, 11, 12, 3, 3, steel)
    for x in range(-32, 40, 16):
        plate(x, 0, 6, 4, 11.6, 3, 1, .8, bronze)


def rocker(m, lit, art):
    def build():
        plate(0, 0, 0, 62, 74, 18, 12, 5, m)
        plate(0, 18 if lit else -18, 8, 56, 32, 6, 9, 3, m)
        z = 14
        glyph = glasslit if lit else ivory
        if art == 'lamp':
            ball(0, -8, z, 12, glyph, .5)
            for i in range(8):
                a = radians(45 * i)
                bar(17 * cos(a), -8 + 17 * sin(a), z, 22 * cos(a), -8 + 22 * sin(a), 4.4, 4, 1.4, glyph)
        else:
            bar(0, -26, z, 0, -10, 8, 5, 2, glyph)
            for s in (-1, 1):
                bar(0, -10, z, s * 14, 7, 7, 5, 2, glyph)
                bar(s * 9, 9, z, s * 20, 9, 6, 5, 2, glyph)
        disc(0, 26, z - 2, 5, 4, 1.4, glasslit if lit else ink)
    return build


def launch():
    disc(0, 4, 0, 62, 22, 8, rust)
    disc(0, 0, 11, 62, 19, 8, red)
    shape(0, 0, 21, [(0, -34), (17, -10), (17, 14), (30, 28), (14, 26), (0, 34), (-14, 26), (-30, 28), (-17, 14), (-17, -10)],
          8, 2.6, cream)
    disc(0, -6, 26, 7.5, 5, 2, red)


rust = mat('Oxblood', '8D210F', .09, .33, .25, .39)


def cover():
    """Hinged at the top edge. Hazard cage over the launch button."""
    face = plate(0, 74, 0, 150, 148, 13, 34, 5, sun)
    pieces = []
    hole(face, 0, 76, 92, 90, 44)
    for i in range(10):
        a = radians(36 * i)
        shape(62 * cos(a), 76 + 61 * sin(a), 7, [(-7, 7), (0, -7), (7, -7), (0, 7)], 2.4, .7, ink)
    rim(0, 76, 7, 100, 98, 48, 5, 4, 1.6, bright)
    bar(-40, 76, 5, 40, 76, 8, 8, 3, steel)
    bar(0, 38, 5, 0, 114, 8, 8, 3, steel)
    plate(0, 141, 9, 62, 14, 14, 6, 4, coral)
    disc(0, 2, 2, 9, 132, 3, gold, 'x')


def planet():
    ball(0, 0, 0, 38, mat('Planet', 'D9628A', 0, .5, .1, .5))
    for y, r in ((-16, 34), (6, 38.4), (22, 31)):
        disc(0, y, 0, r + .4, 7, 2, mat('Band', 'F0A0B0', 0, .5, .1, .4), 'y')
    old = set(s.objects)
    ring(0, 0, 0, 68, 14, 4, 1.4, sun)
    ring(0, 0, 0, 51, 4, 4, 1.4, bright)
    for o in set(s.objects) - old:
        o.rotation_euler = Euler((radians(-72), radians(14), 0))


# Shared ----------------------------------------------------------------------------------
def widedeck():
    oak = mat('Smoked oak', '613925', .015, .5, .12, .66)
    tobacco = mat('Sandalwood', '89512D', .015, .43, .18, .73)
    plate(420, 360, -60, 900, 780, 36, 15, 7, oak)
    plate(420, 360, -25, 838, 718, 37, 24, 6, tobacco)
    for x in (2, 838):
        plate(x, 360, -4, 4, 708, 12, 2, 1, oak)


def boltrod():
    disc(90, 0, 22, 22, 195, 6, gold, 'x')
    disc(-4, 0, 42, 17, 22, 4, bronze)
    disc(-4, 0, 47, 15, 20, 4, bright)


def boltknob():
    ball(0, 0, 0, 41, red, 1.21)


def strap():
    """The hinge arm seen when a door stands open: 47 units from barrel to door face."""
    plate(23.5, 0, 0, 47, 124, 8, 4, 3, bronze)
    plate(23.5, 0, 4, 45, 116, 6, 4, 2.4, gold)
    for y in (-33, 33):
        bolt(24, y, 7, 6)


def icon_lift():
    plate(0, 0, 0, 60, 70, 14, 10, 4, turq)
    plate(0, 0, 8, 50, 60, 7, 6, 3, midnight)
    for side in (-1, 1):
        plate(side * 12.5, 0, 13, 23, 56, 8, 3, 2.4, sun)
    shape(-12.5, 0, 19, [(0, -15), (9, 4), (-9, 4)], 5, 1.6, coral)
    shape(12.5, 0, 19, [(0, 15), (9, -4), (-9, -4)], 5, 1.6, sky)


def icon_latch():
    wire(0, -8, 4, [(-17, 8, 0), (-17, -10, 0), (0, -27, 0), (17, -10, 0), (17, 8, 0)], 6, steel)
    plate(0, 14, 6, 58, 46, 22, 11, 6, sun)
    rim(0, 14, 17, 50, 38, 8, 3, 2, 1, bright)
    disc(0, 9, 17, 8, 5, 2, ink)
    shape(0, 9, 18, [(-3.5, 0), (3.5, 0), (6, 17), (-6, 17)], 4, 1, ink)


group('lift_back', liftback, BOARD, None, 2)
group('lift_front', liftfront, BOARD, None, 2.75)
group('lift_cabin', liftcabin, (-52, -58, 104, 116))
group('lift_frame', liftframe, (-62, -76, 124, 142))
group('lift_door', liftdoor, (-25, -52, 50, 104))
for n, m in HUES.items():
    for lit in (0, 1):
        group(f'lift_{n}{("off", "on")[lit]}', liftbutton(m, lit), (-39, -39, 78, 78))
group('lift_needle', needle, (-9, -32, 18, 42), None, 4)
group('lift_cable', cable, (-4, -28, 8, 56), None, 3)
group('cub_frame', cubbyframe, BOARD, None, 2.75)
for n, k in (('red', 'hook'), ('sun', 'dial'), ('leaf', 'buttons'), ('sky', 'maze')):
    group('cub_' + k, cubbyleaf(HUES[n], k), (-1, -1, 152, 306))
group('cub_hinge', cubbyhinge, (-13, -30, 25, 60))
group('cub_arm', hook, (-22, -22, 146, 58))
group('cub_eye', eye, (-15, -29, 30, 58), None, 4)
group('cub_strike', strike, (-15, -29, 30, 58), None, 4)
group('cub_tongue', tongue, (-27, -12, 54, 24), None, 4)
group('cub_knob', dialknob, (-46, -46, 92, 92))
for n, m in (('red', coral), ('sun', sun), ('sky', sky)):
    for lit in (0, 1):
        group(f'cub_{n}{("off", "on")[lit]}', press(m, lit), (-28, -28, 56, 56))
group('cub_slider', slider, (-26, -26, 52, 52))
group('rk_frame', rocketframe, BOARD, None, 2.5)
group('rk_ship', ship, (-66, -104, 132, 224), None, 4)
group('rk_leg', leg, (-12, -12, 62, 66))
group('rk_flame', flame, (-30, -4, 60, 108))
group('rk_pad', pad, (60, 4, 280, 64))
group('rk_panel', panel, (0, 412, 400, 264))
for n, m in (('lamp', sky), ('leg', leaf)):
    for lit in (0, 1):
        group(f'rk_{n}{("off", "on")[lit]}', rocker(m, lit, n), (-35, -41, 70, 82))
group('rk_horn', push(sun, 'horn'), (-28, -34, 56, 68), None, 4)
group('rk_grab', push(violet, 'arm'), (-28, -34, 56, 68), None, 4)
group('rk_burst', push(coral, 'burst', True), (-30, -30, 60, 60), None, 4)
group('rk_balls', push(sky, 'balls', True), (-30, -30, 60, 60), None, 4)
group('rk_ufo0', saucer(violet, leaf), (-49, -48, 98, 78), None, 4)
group('rk_ufo1', saucer(coral, sky), (-49, -48, 98, 78), None, 4)
group('rk_world0', world(sky, leaf, ((-9, -9, 13), (12, 6, 11), (-6, 16, 8), (13, -15, 7))), (-32, -32, 64, 64), None, 4)
group('rk_world1', world(orange, brown, ((-10, -6, 8), (9, -13, 5), (8, 9, 9), (-9, 14, 5))), (-32, -32, 64, 64), None, 4)
group('rk_claw', claw, (-11, -21, 56, 42), None, 4)
group('rk_reach', reach, (-42, -8, 84, 16), None, 4)
group('rk_launch', launch, (-65, -65, 130, 134))
group('rk_cover', cover, (-78, -10, 156, 162))
group('rk_planet', planet, (-72, -46, 144, 92))
group('walnutwide', widedeck, (0, 0, 840, 720), None, 1.6)
group('boltrod', boltrod, (-48, -25, 240, 50))
group('boltknob', boltknob, (-43, -43, 86, 86))
group('strap', strap, (0, -64, 47, 128))
group('icon_lift', icon_lift, (-38, -40, 76, 80))
group('icon_latch', icon_latch, (-38, -44, 76, 88))
