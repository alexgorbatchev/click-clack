from math import cos, radians, sin

from games import (
    charcoal,
    coral,
    corners,
    hole,
    indigo,
    ivory,
    leaf,
    midnight,
    rust,
    sky,
    steel,
    sun,
    violet,
)
from kit import (
    ball,
    bar,
    bolt,
    bright,
    bronze,
    brown,
    cream,
    disc,
    gold,
    group,
    ink,
    mat,
    plate,
    red,
    rim,
    ring,
    shape,
    shifted,
    star,
    twist,
    wire,
)

paint = mat("Powder blue", "A9CFDC", 0, 0.5, 0.1, 0.34)
lane = mat("Lane blue", "3F7FA0", 0, 0.46, 0.12, 0.4, "y")
crust = mat("Crust", "A65A22", 0, 0.6, 0.02, 0.4)
crumb = mat("Crumb", "F2C27A", 0, 0.62, 0.02, 0.3)
chrome = mat("Chrome", "C9D2DA", 0.85, 0.24, 0.2, 0.12)
blush = mat("Blush", "F07A62", 0, 0.5, 0.05, 0.1)
SHELF = (78, 464, 262, 483.3)
FLOOR = (78, 648, 300, 592)
RAMP = (300, 548, 386, 528)


def rail(a, m, trim):
    bar(*a[:2], 4, *a[2:], 10, 26, 4, m)
    bar(a[0], a[1] - 2.6, 17, a[2], a[3] - 2.6, 3, 3, 1.2, trim)


def back():
    plate(200, 338, -60, 392, 668, 12, 30, 4, paint)
    plate(43, 345, -51, 52, 640, 6, 8, 2, lane)
    for y in range(190, 500, 58):
        shape(43, y, -47, [(0, -13), (13, 5), (5, 5), (5, 14), (-5, 14), (-5, 5), (-13, 5)], 3, 1, cream)
    for x, y, r in ((112, 212, 9), (348, 214, 10), (236, 318, 12), (206, 402, 8), (262, 160, 7)):
        star(x, y, -53, r, lane)
    face = plate(200, 338, -6, 398, 674, 34, 36, 9, coral)
    hole(face, 202, 335, 368, 630, 5)
    # The rim turns the corner where shots leave the lane.
    corner = (
        [(16, 18), (90, 18)]
        + [(88 - 70 * sin(radians(5 * i)), 90 - 70 * cos(radians(5 * i))) for i in range(19)]
        + [(16, 92)]
    )
    shape(0, 0, -7, corner, 34, 2, coral)
    rim(200, 338, 12, 388, 664, 31, 4, 3, 1.4, bright)
    # Solid wood below the floor, with a bay for the big button.
    shape(0, 0, -20, [(20, 652), (78, 648), (300, 592), (300, 548), (388, 528), (388, 652)], 30, 3, indigo)
    bar(72, 158, 2, 72, 594, 10, 30, 4, sun)
    rail(SHELF, brown, gold)
    rail(RAMP, sun, bright)
    rail(FLOOR, sun, bright)
    bar(189, 524, 4, 189, 550, 10, 26, 4, sun)
    bar(300, 552, 4, 300, 590, 10, 26, 4, sun)
    for x, y in ((189, 550), (300, 550)):
        bolt(x, y, 19, 6, 35)
    disc(344, 607, -4, 39, 10, 3, bronze)
    disc(128, 545, -46, 42, 6, 2, midnight)
    # Posts behind the gadgets that hang on the wall.
    disc(280, 424, -46, 11, 12, 3, bronze)
    for x, y in ((150, 120), (235, 92), (318, 130)):
        disc(x, y, -48, 31, 8, 3, lane)
    corners((15, 385), (15, 661), 13, 4.6)


def plank():
    plate(0, 0, 0, 176, 12, 22, 6, 3.4, coral)
    for x in (-60, -30, 30, 60):
        plate(x, 0, 11, 13, 11.4, 2, 2, 0.8, ivory)
    for x in (-82, 82):
        ball(x, 0, 6, 7.4, gold)


def bumper(m):
    def build():
        disc(0, 0, 0, 27, 12, 4, bronze)
        disc(0, 0, 8, 26, 12, 5, m)
        ring(0, 0, 15, 20, 3, 4, 1.4, bright)
        ball(0, 0, 13, 15, m, 0.6)
        star(0, 0, 22, 9, ivory)

    return build


def toaster():
    plate(0, 32, -4, 84, 10, 24, 4, 3, charcoal)
    plate(0, 0, 0, 98, 66, 34, 20, 9, chrome)
    plate(0, 6, 17, 84, 40, 5, 12, 2.4, coral)
    star(-20, 6, 21, 13, sun)
    plate(0, -31, 6, 78, 5, 26, 2, 1.4, ink)
    # Lever and browning dial.
    plate(24, 4, 20, 6, 30, 3, 3, 1.2, ink)
    disc(24, 22, 21, 5, 4, 1.4, gold)


def lever():
    plate(0, 0, 0, 20, 9, 12, 4, 3, ivory)


def toast():
    slices = [(-15, 20), (-15, -4), (-19, -10), (-15, -19), (0, -22), (15, -19), (19, -10), (15, -4), (15, 20)]
    shape(0, 0, 0, slices, 9, 3.4, crust)
    shape(0, 0, 4, [(x * 0.8, y * 0.82) for x, y in slices], 5, 2, crumb)
    for x in (-6, 6):
        ball(x, -5, 7, 2.6, ink, 0.6)
        ball(x * 1.7, 2, 6.4, 2.4, blush, 0.4)
    wire(0, 3, 7, [(-5, 0, 0), (0, 4, 0), (5, 0, 0)], 1.3, ink)


def box():
    plate(0, 0, 0, 92, 74, 40, 7, 4, sun)
    plate(0, 0, 19, 76, 58, 4, 6, 2, violet)
    rim(0, 0, 21, 78, 60, 7, 4, 3, 1.2, bright)
    star(0, 0, 23, 21, coral)
    for x in (-39, 39):
        for y in (-30, 30):
            bolt(x, y, 20, 3.6)


def lid():
    plate(-46, 0, 0, 94, 11, 40, 5, 3.4, coral)
    ball(-88, -2, 20, 5, gold)
    disc(0, 0, 14, 7, 14, 3, gold)


def coil():
    turns = [(16 * cos(radians(45 * i)), 40 - 80 * i / 40, 16 * sin(radians(45 * i))) for i in range(41)]
    wire(0, 0, 0, turns, 3, steel)


def blades():
    for i in range(4):
        shifted(
            lambda i=i: shape(
                0,
                0,
                0,
                [(-4, -4), (-13, -20), (-9, -31), (3, -31), (8, -18), (4, -4)],
                5,
                2,
                (sun, coral, leaf, sky)[i],
            ),
            0,
            0,
            0,
            90 * i,
        )
    disc(0, 0, 4, 9, 9, 3, gold)


def cage():
    ring(0, 0, 0, 39, 7, 22, 3, sky)
    ring(0, 0, 11, 37, 3, 5, 1.6, bright)
    for r in (13, 24):
        ring(0, 0, 11, r, 1.8, 3, 0.8, chrome)
    for i in range(6):
        a = radians(30 + 60 * i)
        bar(8 * cos(a), 8 * sin(a), 11, 34 * cos(a), 34 * sin(a), 2, 3, 0.9, chrome)
    ball(0, 0, 11, 7, coral, 0.6)


def domino(m, pips):
    def build():
        plate(0, 0, 0, 12, 50, 26, 3, 2.4, m)
        for y in pips:
            disc(0, y, 13, 2.8, 2, 0.7, ivory)

    return build


def flap():
    plate(0, 62, 0, 6, 126, 14, 3, 2, bright)
    disc(0, 0, 4, 6, 12, 2, bronze)


def leafdoor():
    plate(24, 0, 0, 50, 10, 24, 4, 3, coral)
    for x in (12, 26, 40):
        twist(plate(x, 0, 12.5, 5, 9, 1.4, 1, 0.4, ivory), 28)


def cannon():
    plate(0, 34, -8, 50, 34, 20, 8, 5, brown)
    prof = plate(0, -4, 0, 42, 82, 36, 13, 9, indigo)
    plate(0, -42, 4, 50, 13, 42, 6, 5, gold)
    plate(0, -8, 4, 45, 8, 38, 4, 3, gold)
    plate(0, 24, 4, 46, 8, 38, 4, 3, gold)
    star(0, -25, 19, 9, sun)
    for x in (-15, 15):
        disc(x, 38, 12, 13, 8, 3, coral)
        disc(x, 38, 17, 5, 5, 1.6, gold)
    return prof


def bigstar():
    disc(0, 3, 0, 39, 20, 7, rust)
    disc(0, 0, 10, 39, 18, 7, red)
    star(0, 0, 21, 24, sun)


def porthole():
    ring(0, 0, 0, 44, 11, 14, 4, bronze)
    ring(0, 0, 6, 42, 8, 10, 3, gold)
    ring(0, 0, 11, 43, 2.6, 4, 1.2, bright)
    for i in range(6):
        a = radians(60 * i)
        bolt(38.4 * cos(a), 38.4 * sin(a), 11, 3)


group("wl_back", back)
group("wl_plank", plank)
for n, m in (("red", coral), ("sun", sun), ("sky", sky)):
    group("wl_bump_" + n, bumper(m))
group("wl_toaster", toaster)
group("wl_lever", lever)
group("wl_toast", toast)
group("wl_box", box)
group("wl_lid", lid)
group("wl_coil", coil)
group("wl_fan", blades)
group("wl_cage", cage)
for i, (m, pips) in enumerate(((coral, (-14, 0, 14)), (sun, (-10, 10)), (leaf, (-16, -5, 5, 16)), (sky, (0,)))):
    group(f"wl_tile{i}", domino(m, pips))
group("wl_flap", flap)
group("wl_trap", leafdoor)
group("wl_cannon", cannon)
group("wl_star", bigstar)
group("wl_ring", porthole)
