"""Every rendered part of the Ferris wheel board. Usage: render <piece>... | all"""
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).parent))
sys.dont_write_bytecode = True
from kit import *

HUB = (200, 196)
R = 116
CRANK = (104, 533)
PINION = (171.8, 457.7)
ROWS = (455, 533, 611)
PIVOT = 276

plum = mat('Plum enamel', '9A2A68', .02, .33, .35, .3)
grape = mat('Grape', '5A2560', 0, .42, .2, .42)
mulberry = mat('Mulberry', '7F2F66', 0, .42, .2, .42)
night = mat('Aubergine', '32143C', 0, .5, .12, .4)
ivory = mat('Ivory enamel', 'F6E8CC', .02, .3, .4, .16)
shade = mat('Ivory edge', 'D8BE93', .03, .4, .2, .25)
coral = mat('Coral', 'E8432C', .03, .3, .35, .28)
sky = mat('Sky enamel', '1C7FCC', .04, .3, .35, .3)
sun = mat('Sun enamel', 'FFB51C', .03, .32, .32, .28)
leaf = mat('Leaf enamel', '3FA546', .02, .31, .3, .28)

GLASS = {
    'red': ('8E1B1B', 'F00A02', 'FF7A3C'),
    'sun': ('9A6A10', 'FF9C00', 'FFE680'),
    'sky': ('144C8C', '0A78FF', 'A6E4FF'),
}
warm = ('8C6A42', 'FFB02E', 'FFEBA8')


def frames(name, fun, box, count, sector, px=2.6):
    """The part holds still while the studio turns around it. Drawn back at the
    matching angle the highlights stay put, as they do on a real spinning part."""
    if name not in sys.argv and 'all' not in sys.argv:
        return
    clear()
    fun()
    for i in range(count):
        rig.rotation_euler.z = radians(sector * i / count)
        render(f'{name}-{i:02}', box, px)
    rig.rotation_euler.z = 0


def clipped(pts, x0, y0, x1, y1):
    for axis, bound, sign in ((0, x0, 1), (0, x1, -1), (1, y0, 1), (1, y1, -1)):
        out = []
        for a, b in zip(pts, pts[1:] + pts[:1]):
            da, db = sign * (a[axis] - bound), sign * (b[axis] - bound)
            if da >= 0:
                out.append(a)
            if (da > 0 > db) or (da < 0 < db):
                t = da / (da - db)
                out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
        pts = out
    return pts


def gearpts(teeth, r, depth):
    pts = []
    pitch = 360 / teeth
    for j in range(teeth):
        for u, rad in ((-.27, r - depth), (-.15, r), (.15, r), (.27, r - depth)):
            a = radians((j + u) * pitch)
            pts.append((cos(a) * rad, sin(a) * rad))
    return pts


def beads():
    """Marquee sockets, bottom left up and over to bottom right."""
    spots = [(12, y) for y in range(376, 60, -45)]
    spots += [(30, 28), (72, 12), (117, 12), (160, 12)]
    return spots + [(400 - x, y) for x, y in reversed(spots)]


def back():
    plate(200, 338, -44, 398, 674, 26, 36, 10, night)
    # Inlaid sunburst radiates from the axle.
    hx, hy = HUB
    for i in range(24):
        a, b = radians(15 * i - 7.3), radians(15 * i + 7.3)
        far = 620
        wedge = [(hx + 8 * cos(a), hy + 8 * sin(a)), (hx + far * cos(a), hy + far * sin(a)),
                 (hx + far * cos(b), hy + far * sin(b)), (hx + 8 * cos(b), hy + 8 * sin(b))]
        pts = clipped(wedge, 19, 19, 381, 420)
        if len(pts) > 2:
            shape(0, 0, -29, pts, 9 + (i % 2) * 3, 1.3, (grape, mulberry)[i % 2])
    for x, y, r, turn in ((50, 62, 11, 8), (350, 62, 11, -8), (39, 330, 10, -12), (361, 330, 10, 12),
                          (88, 384, 7, 10), (312, 384, 7, -10)):
        twist(star(x, y, -21, r, bright), turn)
    # Trestle that carries the axle.
    for side in (-1, 1):
        bar(200, 190, -9, 200 + side * 92, 424, 23, 16, 5, bronze)
        bar(200, 190, 0, 200 + side * 92, 424, 17, 10, 4, gold)
    bar(143, 336, -5, 257, 336, 15, 12, 4, bronze)
    bar(143, 336, 2, 257, 336, 11, 8, 3, gold)
    for x in (142, 258):
        bolt(x, 336, 8, 6, 30)
    disc(200, 196, 4, 27, 16, 4, bronze)
    # Carnival frame with a socket for each marquee lamp.
    rim(200, 338, -8, 398, 674, 36, 40, 23, 8, plum)
    rim(200, 338, 13, 355, 631, 17, 5, 5, 1.6, gold)
    rim(200, 338, 10, 392, 668, 34, 5, 3, 1.4, bright)
    for x, y in beads():
        disc(x, y, 13, 9.4, 6, 2, bronze)
        disc(x, y, 16, 7.6, 4, 1.4, night)
    # Bell bracket hangs from the arch.
    plate(200, 17, 15, 44, 24, 12, 8, 4, bronze)
    plate(200, 15, 21, 40, 20, 9, 7, 3, gold)
    deck()


def deck():
    plate(200, 538, -2, 392, 268, 30, 31, 9, night)
    plate(200, 535, 13, 390, 263, 22, 30, 7, shade)
    plate(200, 533, 17, 387, 259, 21, 29, 7, ivory)
    rim(200, 533, 27, 375, 247, 24, 4, 3, 1.3, gold)
    for x in (24, 376):
        for y in (418, 648):
            bolt(x, y, 28, 8, 35)
    # Crank well, with a window for the drive pinion.
    x, y = CRANK
    disc(*PINION, 26, 35, 7, 2.5, bronze)
    disc(*PINION, 28, 32, 6, 2, night)
    disc(x, y, 27, 87, 9, 3, bronze)
    ring(x, y, 31, 86, 4, 5, 1.6, bright)
    disc(x, y, 28, 82, 9, 2, night)
    for i, y in enumerate(ROWS):
        # One pressed enamel escutcheon per switch, tinted to match its bulbs.
        plate(295, y, 28, 163, 70, 9, 22, 3, bronze)
        plate(295, y - 1, 32, 159, 66, 9, 21, 3.6, (coral, sun, sky)[i])
        rim(295, y - 1, 37, 149, 56, 16, 3, 2.5, 1, bright)
        plate(PIVOT, y, 36, 90, 27, 8, 13.5, 3, bronze)
        plate(PIVOT, y, 39, 84, 21, 5, 10.5, 1.5, ink)
        disc(PIVOT, y, 40, 17, 12, 3, bronze)
        disc(PIVOT, y, 46, 14, 8, 3, gold)
        # The jewel this lever points at when it is on.
        disc(349, y, 38, 14.7, 9, 3, bronze)
        disc(349, y, 43, 12.5, 5, 2, night)


def wheel():
    for i in range(8):
        a = radians(45 * i)
        x, y = 113 * cos(a), 113 * sin(a)
        bar(18 * cos(a), 18 * sin(a), -2, x, y, 13, 10, 3.5, shade)
        bar(18 * cos(a), 18 * sin(a), 3, x, y, 8.5, 9, 3, ivory)
        # Cross ties between the spokes.
        b = radians(45 * i + 45)
        bar(62 * cos(a), 62 * sin(a), 0, 62 * cos(b), 62 * sin(b), 6.5, 7, 2.4, gold)
        disc(62 * cos(a), 62 * sin(a), 8, 6.6, 5, 1.7, bright)
    ring(0, 0, -1, 131, 24, 14, 4, plum)
    ring(0, 0, 5, 131, 4.6, 14, 1.9, gold)
    ring(0, 0, 5, 111, 4.6, 14, 1.9, gold)
    ring(0, 0, 6, 126, 14.5, 7, 2, ivory)
    for i in range(12):
        a = radians(15 + 30 * i)
        disc(R * cos(a), R * sin(a), 10, 11.4, 8, 2, bronze)
        disc(R * cos(a), R * sin(a), 14, 9.6, 4, 1.3, night)
    for i in range(4):
        a = radians(90 * i)
        disc(R * cos(a), R * sin(a), 11, 10, 10, 3, gold)
    disc(0, 0, 8, 31, 14, 4, bronze)
    disc(0, 0, 15, 28, 9, 3, coral)
    ring(0, 0, 19, 27.5, 3.4, 5, 1.6, bright)
    pts = []
    for i in range(16):
        a = radians(22.5 * i)
        rad = 21 if i % 2 == 0 else 11.5
        pts.append((rad * cos(a), rad * sin(a)))
    slab(0, 0, 22, pts, 9, 2, gold)
    ball(0, 0, 26, 8.5, bright, .7)


def car(body):
    """An open cabin. The passenger shows through the window."""
    def build():
        for x in (-37, 37):
            plate(x, 42, 5, 7, 56, 11, 3, 2.3, gold)
        # Canopy with scalloped trim.
        shape(0, 0, 6, [(-44, 21), (-41, 13), (-30, 6), (-14, 2), (14, 2), (30, 6), (41, 13), (44, 21)],
              26, 5, body)
        for i in range(7):
            disc(-36 + 12 * i, 20, 15, 6.9, 9, 2.4, (ivory, body)[i % 2])
        plate(0, 16.5, 20, 88, 6, 6, 3, 1.8, bright)
        # Tub with a rolled rim and riveted skirt.
        shape(0, 0, 9, [(-43, 66), (43, 66), (40, 78), (32, 87), (16, 90), (-16, 90), (-32, 87), (-40, 78)],
              30, 7, body)
        plate(0, 66, 19, 90, 9, 13, 4.5, 3.2, gold)
        plate(0, 65, 24, 86, 3.6, 5, 1.8, 1.2, bright)
        star(0, 78, 25, 8, ivory)
        for x in (-26, 26):
            bolt(x, 77.5, 23.5, 3.4)
        disc(0, 0, 19, 11, 12, 3, bronze)
        bolt(0, 0, 25, 8)
    return build


def glass(tint, lit):
    off, on, core = tint
    def build():
        disc(0, 0, -1, 19, 5, 2, gold)
        ring(0, 0, 2, 19.4, 3.4, 6, 1.6, bright)
        if lit:
            ball(0, 0, 0, 16, mat('Lit', on, 0, .3, .12, .02, emission=.55), .82)
            for i in range(8):
                a = radians(45 * i)
                ball(9.3 * cos(a), 9.3 * sin(a), 10.4, 2.1, mat('Facet', core, 0, .2, .2, .02, emission=.75), .5)
            ball(0, 0, 9.6, 5.6, mat('Core', core, 0, .2, .2, .02, emission=1.9), .7)
        else:
            ball(0, 0, 0, 16, mat('Unlit', off, .1, .13, .8, .05), .82)
            for i in range(8):
                a = radians(45 * i)
                ball(9.3 * cos(a), 9.3 * sin(a), 10.4, 2.3, mat('Facet', off, .1, .12, .9, .02), .5)
            ball(-5, -6, 11, 2.7, ivory, .4)
    return build


def gear():
    cut(slab(0, 0, 0, gearpts(24, 80, 8), 13, 2.2, gold), disc(0, 0, 0, 54, 60, 0, None))
    ring(0, 0, 7, 69.5, 4, 3, 1.2, bright)
    ring(0, 0, 7, 59, 3, 3, 1.1, bronze)
    disc(0, 0, -4, 56, 8, 2, coral)
    for i in range(6):
        a = radians(60 * i)
        twist(plate(36 * cos(a), 36 * sin(a), 2, 36, 11, 8, 5, 3, ivory), 60 * i)
    disc(0, 0, 3, 23, 12, 3, bronze)


def pinion():
    slab(0, 0, 0, gearpts(8, 29.3, 8), 12, 2.2, bright)
    disc(0, 0, 6, 13, 6, 2, bronze)
    bolt(0, 0, 9, 7.5)


def arm():
    """Points along +x from the axle to the grip."""
    bar(0, 0, 0, 54, 0, 34, 15, 5, bronze)
    bar(0, 0, 7, 54, 0, 29, 11, 4.4, gold)
    bar(17, 0, 14, 42, 0, 10, 5, 1.8, coral)
    disc(0, 0, 12, 21, 13, 4, bronze)
    disc(0, 0, 18, 18, 9, 3, bright)
    disc(54, 0, 13, 17, 9, 3, bronze)


def grip():
    disc(0, 0, -6, 22, 14, 4, gold)
    ball(0, 0, 14, 30, coral, 1.05)


def shaft():
    """Tapered lever, laid along +x and foreshortened as it stands up."""
    B.ops.mesh.primitive_cone_add(vertices=96, radius1=10, radius2=7, depth=40,
                                  location=(20, 0, 0), rotation=(0, pi / 2, 0))
    finish(B.context.object, bright, 1.2)


def tip(m):
    def build():
        disc(0, 0, -8, 15, 10, 3, gold)
        ball(0, 0, 8, 26, m, 1.05)
    return build


def gong():
    bolt(0, 0, 0, 6)
    wire(0, 0, -3, [(0, 0, 0), (0, 11, 0)], 3, bronze)
    ball(0, 48, 2, 7.5, bronze)
    ball(0, 28, 0, 19.5, gold, .9)
    disc(0, 34, 0, 20.5, 14, 3.2, gold, 'y')
    disc(0, 43, 0, 26, 7, 3, bright, 'y')
    disc(0, 22, 0, 19.4, 3, 1.2, bright, 'y')


def icon():
    # Five little hanging cars, legible even next to the loose marble tab.
    disc(0, -6, -12, 37, 8, 3, plum)
    ring(0, -6, -4, 40, 9, 9, 3, gold)
    ring(0, -6, 2, 38, 6, 7, 2, ivory)
    for i in range(5):
        a = radians(72 * i - 90)
        bar(0, -6, 0, 35 * cos(a), 35 * sin(a) - 6, 6, 6, 2.2, ivory)
    for side in (-1, 1):
        bar(0, -6, 8, side * 18, 42, 9, 10, 3, bright)
    plate(0, 44, 12, 63, 9, 10, 4, 2, bright)
    disc(0, -6, 15, 11, 8, 3, bronze)
    disc(0, -6, 20, 9.5, 8, 3, red)
    ball(0, -6, 24, 5, bright, .7)
    for i, m in enumerate((coral, sun, sky, coral, leaf)):
        a = radians(72 * i - 90)
        x, y = 35 * cos(a), 35 * sin(a) - 6
        plate(x, y + 5, 14, 22, 21, 9, 6, 3, m)
        plate(x, y + 3, 19, 16, 8, 4, 3, 1.8, ivory)
        plate(x, y - 4, 20, 25, 7, 9, 3, 2.8, m)
        plate(x, y + 8, 20, 23, 5, 7, 2.4, 1.8, m)


board = (0, 0, 400, 676)
group('sb_back', back, board, None, 2.75)
frames('sb_wheel', wheel, (-134, -134, 268, 268), 4, 90, 2.6)
for name, m in (('fox', coral), ('bunny', sky), ('bear', sun), ('raccoon', leaf)):
    group('sb_' + name, car(m), (-48, -13, 96, 106), None, 3)
for name, tint in list(GLASS.items()) + [('bead', warm)]:
    for lit in (0, 1):
        group(f'sb_{name}{("off", "on")[lit]}', glass(tint, lit), (-21, -21, 42, 42), None, 3 if name != 'bead' else 1.6)
frames('sb_gear', gear, (-83, -83, 166, 166), 2, 60, 2.6)
frames('sb_pinion', pinion, (-31, -31, 62, 62), 3, 45, 2.6)
frames('sb_arm', arm, (-24, -24, 102, 48), 12, 360, 2.6)
group('sb_grip', grip, (-33, -33, 66, 66), None, 3)
group('sb_shaft', shaft, (0, -12, 40, 24), None, 3)
for name, m in (('red', coral), ('sun', sun), ('sky', sky)):
    group('sb_tip' + name, tip(m), (-29, -29, 58, 58), None, 3)
group('sb_gong', gong, (-29, -9, 58, 68), None, 3)
group('sb_icon', icon, (-52, -52, 104, 104), None, 2)
