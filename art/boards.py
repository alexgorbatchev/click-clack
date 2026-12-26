"""Geometry for the shelf, door, railway and marble run."""

import random
from math import cos, pi, radians, sin

import bpy as B
from kit import (
    ball,
    bar,
    black,
    bolt,
    bright,
    bronze,
    brown,
    chestnut,
    cobalt,
    cream,
    cut,
    disc,
    emerald,
    gold,
    group,
    ink,
    jade,
    lemon,
    marine,
    mat,
    petrol,
    pine,
    plate,
    red,
    ribbon,
    rim,
    ring,
    shape,
    slab,
    star,
    teal,
    turq,
    twist,
    umber,
    walnut,
    wire,
    wood,
    yellow,
)


def doorframe():
    plate(200, 338, -38, 398, 674, 24, 35, 10, petrol)
    plate(200, 338, -24, 370, 650, 16, 32, 6, umber)
    plate(200, 338, -16, 346, 628, 10, 30, 4, chestnut)
    rim(200, 338, -12, 362, 645, 34, 19, 19, 6, walnut)
    rim(200, 338, -8, 388, 667, 36, 21, 21, 6, umber)
    rim(200, 338, 1, 398, 674, 37, 21, 24, 6, turq)
    # Shelves and raised molding behind the door.
    rim(200, 279, -6, 314, 332, 35, 8, 12, 3, bronze)
    rim(200, 279, -3, 310, 328, 33, 9, 9, 4, wood)
    plate(200, 450, 1, 324, 22, 21, 9, 5, walnut)
    plate(200, 446, 9, 324, 10, 13, 4, 3, wood)
    plate(200, 553, -4, 198, 79, 19, 39, 5, umber)
    plate(200, 551, 6, 192, 74, 20, 36, 9, jade)
    for x in (174, 206):
        for dy, angle in [(-11, 38), (11, -38)]:
            twist(plate(x + 9, 551 + dy, 19, 39, 11, 10, 5, 3, cream), angle)


def doorface():
    cut(plate(200, 338, 1, 342, 618, 19, 23, 7, teal), disc(200, 166, 0, 101, 80, 0, None))
    # Brass porthole
    ring(200, 166, 12, 124, 23, 13, 5, bronze)
    ring(200, 166, 18, 121, 20, 13, 4, gold)
    ring(200, 166, 11, 106, 7, 37, 2, umber)
    ring(200, 166, 27, 124, 21, 14, 4, gold)
    ring(200, 166, 31, 125, 4, 7, 1.8, bright)
    ring(200, 166, 31, 105, 4, 8, 1.9, bright)
    for i in range(8):
        a = pi * i / 4
        bolt(200 + 114 * cos(a), 166 + 114 * sin(a), 34, 7.7)
    # Slide plate
    plate(190, 372, 16, 282, 136, 17, 19, 6, bronze)
    plate(190, 370, 22, 281, 133, 14, 19, 5, gold)
    rim(190, 370, 29, 275, 126, 17, 4, 3, 1.2, bright)
    for x in (68, 312):
        for y in (323, 417):
            bolt(x, y, 30, 10.5)
    plate(161, 372, 29, 199, 36, 6, 18, 2, bronze)
    plate(161, 372, 32, 196, 30, 4, 15, 2, umber)
    # Lock and pull mounts
    for x in (217, 320):
        disc(x, 521, 17, 27, 15, 5, bronze)
        disc(x, 521, 26, 25, 8, 3, gold)
        disc(x, 521, 30, 20, 5, 2, bright)
    disc(116, 545, 15, 64, 15, 5, bronze)
    disc(116, 545, 24, 62, 14, 6, gold)
    ring(116, 545, 30, 60, 4, 4, 1.6, bright)
    disc(116, 545, 31, 49, 5, 2, umber)
    disc(116, 545, 34, 45, 7, 2, bronze)
    disc(116, 545, 37, 43, 5, 2, gold)
    for x in (61, 171):
        bolt(x, 545, 31, 5, -45)
    for y in (98, 578):
        plate(39, y, 17, 18, 100, 12, 7, 3, gold)
        for dy in (-33, 33):
            bolt(42, y + dy, 23, 4.65)


def hinge():
    # Fixed end of the hinge & barrel.
    plate(12, 0, 15, 19, 100, 14, 8, 3, gold)
    for dy in (-33, 33):
        bolt(11.8, dy, 22, 6.9)
    disc(27, 0, 25, 9, 111, 3, bronze, "y")
    for y in (-37, 0, 37):
        disc(27, y, 26, 9.8, 35, 2.2, gold, "y")


def keeper(x=370):
    plate(x, 372, 20, 50, 137, 25, 12, 4, bronze)
    plate(x, 371, 33, 49, 135, 13, 12, 4, gold)
    for y in (322, 420):
        bolt(x, y, 39, 10)
    disc(x, 372, 46, 34, 47, 5, gold, "x")
    for k in (-21, 21):
        disc(x + k, 372, 46, 34.5, 4, 1.7, bright, "x")


def sleeve():
    plate(269, 372, 36, 59, 86, 17, 12, 5, bronze)
    disc(269, 372, 46, 35, 58, 6, gold, "x")
    for k in (-26, 26):
        disc(269 + k, 372, 46, 35.5, 4, 1.7, bright, "x")


def pull():
    wire(
        0,
        0,
        0,
        [
            (-51, 0, 0),
            (-51, 7, 26),
            (-47, 24, 41),
            (-33, 33, 44),
            (0, 35, 45),
            (33, 33, 44),
            (47, 24, 41),
            (51, 7, 26),
            (51, 0, 0),
        ],
        18,
        yellow,
    )
    for x in [-51, 51]:
        ball(x, 1, 20, 18.3, yellow, 1.31)
        bolt(x, 1, 48, 8)


def key():
    disc(0, 0, 6, 14, 12, 2, bronze)
    plate(-19, 0, 19, 66, 19, 19, 5, 4, cobalt)
    for x in [-45, -29]:
        plate(x, -14, 19, 11, 24, 18, 5, 3.5, cobalt)
    ring(29, 0, 19, 29, 15, 21, 5, cobalt)


group("doorframe", doorframe)
group("leaf", doorface)
group("hinge", hinge)
group("keeper", keeper)
group("sleeve", sleeve)
group("key", key)
group("pull", pull)
fire = mat("Cab window", "FFC54A", 0, 0.4, 0.1, 0.18, emission=2.1)
ivory = mat("Lamplight", "FFF3B9", 0.04, 0.2, 0.26, 0.2, emission=2.6)
rust = mat("Oxblood", "8D210F", 0.09, 0.33, 0.25, 0.39)
charcoal = mat("Gunmetal", "323440", 0.5, 0.31, 0.2, 0.23)
blue = mat("Bluebell", "1F80D0", 0.05, 0.33, 0.26, 0.46)
spruce = mat("Forest", "18876C", 0.04, 0.35, 0.27, 0.39)


def engine():
    # Roof, window trim and boiler.
    plate(186, 76, 0, 86, 121, 63, 8, 6, rust)
    plate(186, 62, 30, 84, 95, 19, 8, 3, red)
    for x in (168, 203):
        plate(x, 60, 40, 32, 50, 5, 13, 2, rust)
        plate(x, 60, 43, 28.5, 47, 4, 12.5, 1, gold)
        plate(x, 60, 45, 24.5, 43, 3, 11, 1.4, fire)
        plate(x, 81, 49, 30, 5, 6, 2, 1, bright)
        plate(x - 6, 56, 47, 3, 26, 2, 1, 0.6, ivory)
    plate(186, 21, 41, 104, 13, 22, 5, 4, rust)
    plate(186, 13, 40, 110, 16, 19, 7, 5, red)
    plate(184, 103, 47, 96, 10, 15, 4, 2, red)
    for x in (152, 220):
        bolt(x, 103, 54, 2.5)
    disc(105, 84, 8, 34, 129, 6, red, "x")
    for x in (57, 132):
        disc(x, 84, 8, 35, 6, 1.7, gold, "x")
    disc(39, 84, 8, 35, 23, 4, charcoal, "x")
    disc(27, 84, 8, 32, 8, 2, black, "x")
    # Smokestack and steam dome.
    disc(60, 49, 12, 21, 13, 4, black, "y")
    disc(60, 38, 12, 15, 38, 4, charcoal, "y")
    disc(60, 33, 12, 19, 14, 3, black, "y")
    disc(60, 23, 12, 23, 12, 4, gold, "y")
    disc(60, 18, 12, 23.9, 4, 1.6, bright, "y")
    disc(109, 49, 12, 19, 10, 2.5, bronze, "y")
    ball(109, 47, 12, 15, bright)
    disc(109, 48, 14, 16, 4, 1.4, gold, "y")
    bolt(109, 31, 13, 4)
    # Headlight and cowcatcher.
    disc(32, 84, 35, 20, 16, 4, bronze)
    disc(32, 84, 43, 18, 13, 3, bright)
    disc(32, 84, 50, 13.8, 6, 2, gold)
    ball(32, 84, 54, 11.2, ivory, 0.55)
    plate(132, 126, 11, 221, 17, 27, 5, 4, black)
    plate(129, 114, 35, 217, 10, 11, 3.2, 3, ribbon)
    plate(128, 117, 40, 220, 4, 5, 2, 1.3, gold)
    shape(0, 0, 20, [(22, 123), (50, 123), (54, 170), (1, 170)], 14, 3, rust)
    for j in range(4):
        bar(23 + j * 8, 125, 32, 5 + j * 15, 170, 7, 10, 2.7, red)
    plate(28, 170, 35, 55, 9, 16, 3, 2.4, red)
    plate(25, 121, 38, 46, 10, 12, 4, 2, red)
    disc(238, 130, 18, 4, 38, 1.7, black, "x")


def wheel():
    disc(0, 0, 0, 30, 13, 3, black)
    disc(0, 0, 7, 26, 5, 2, bronze)
    disc(0, 0, 10, 25, 8, 2, rust)
    ring(0, 0, 16, 25, 5, 9, 1.8, red)
    for j in range(4):
        twist(plate(0, 0, 15, 44, 5.5, 7, 2.5, 1.8, red), j * 45)
    disc(0, 0, 20, 9, 8, 2, gold)
    disc(0, 0, 24, 6, 6, 2, bright)
    disc(0, 0, 27, 2, 4, 1, bronze)


def rod():
    plate(66, 0, 0, 146, 9, 7, 4, 2, bronze)
    plate(66, 0, 3, 140, 7, 6, 3, 2, gold)
    for x in [0, 66, 132]:
        disc(x, 0, 4, 8, 7, 2, bright)
        bolt(x, 0, 8, 4.5)


def coach(body, trim):
    plate(90, 103, 0, 214, 10, 14, 4, 3, black)
    plate(90, 89, 6, 180, 93, 21, 10, 5, body)
    plate(90, 124, 18, 183, 12, 16, 4, 3, trim)
    plate(90, 46, 17, 192, 16, 17, 7, 4, trim)
    plate(90, 37, 18, 184, 13, 15, 6, 3, cream)
    for j in range(3):
        x = 33 + 57 * j
        plate(x, 84, 18, 48, 52, 9, 11, 3, gold)
        plate(x, 84, 24, 43, 47, 6, 9, 2, fire if j != 1 else umber)
        plate(x, 108, 28, 53, 6, 8, 3, 2, bright)
    for x in [14, 166]:
        bolt(x, 124, 26, 4)


def track():
    for x in range(-20, 440, 37):
        twist(plate(x, 332, 3, 24, 30, 19, 4, 3, walnut), -14)
    plate(200, 327, 14, 416, 14, 14, 3, 3, bronze)
    plate(200, 322, 20, 415, 8, 11, 3, 2.5, gold)
    for x in range(-20, 440, 37):
        bolt(x + 3, 328, 25, 3.4)


group("engine", engine)
group("rod", rod)
group("wheel", wheel)
group("coachblue", lambda: coach(blue, gold))
group("coachgreen", lambda: coach(spruce, lemon))
group("track", track)


def sign():
    plate(62, 221, 2, 29, 376, 19, 9, 5, wood)
    plate(62, 221, 12, 25, 373, 9, 7, 4, pine)
    for i, angle in enumerate([-36, 36]):
        z = i * 15 + 21
        twist(plate(62, 80, z, 131, 26, 14, 5, 3, cream), angle)
        for t in (-39, 39):
            x = 62 + cos(radians(angle)) * t
            y = 80 + sin(radians(angle)) * t
            twist(plate(x, y, z + 7, 27, 25.8, 2, 1.4, 0.9, ribbon), angle)
    bolt(62, 80, 44, 9.8)
    plate(62, 158, 23, 92, 33, 14, 10, 4, black)
    for x in (34, 90):
        disc(x, 158, 33, 29.6, 23, 4, black)
        disc(x, 158, 46, 28, 14, 4, charcoal)
        ring(x, 158, 53, 26, 5, 7, 1.9, black)
    plate(62, 416, 18, 106, 32, 30, 9, 5, wood)
    plate(62, 370, 33, 73, 84, 31, 12, 5, bronze)
    plate(62, 370, 44, 68, 79, 16, 10, 5, gold)
    for x in (38, 86):
        for y in (343, 397):
            bolt(x, y, 53, 4.5, -27)


def arm():
    plate(155, 0, 1, 326, 32, 14, 7, 4, cream)
    for i in range(5):
        x = 36 + i * 59
        shape(x, 0, 8.1, [(-8, -16), (22, -16), (8, 16), (-22, 16)], 1.8, 0.7, ribbon)
    for x in (23, 306):
        bolt(x, 0, 9, 3.5)


def pivot():
    disc(0, 0, 1, 26, 14, 4, bronze)
    disc(0, 0, 8, 24, 13, 4, gold)
    ring(0, 0, 15, 22, 2.6, 3, 1.2, bright)
    bolt(0, 0, 16, 12)


def lamp(m, em):
    disc(0, 0, 1, 20.5, 6, 2, m)
    disc(0, 0, 4, 18.5, 5, 2, m)
    for r, n in [(0, 1), (5.2, 6), (10.1, 12), (14.5, 18)]:
        for i in range(n):
            a = i * pi * 2 / n
            ball(cos(a) * r, sin(a) * r, 6.35, 1.93, em, 0.62)
    ring(0, 0, 6, 21, 1.9, 3, 1, m)
    ball(-9, -12, 8, 2.75, cream, 0.35)


redled = mat("Red lens", "EC1705", 0.06, 0.21, 0.5, emission=0.52)
lowred = mat("Unlit red", "6C1B15", 0.06, 0.21, 0.5, 0.1)
greenled = mat("Green lens", "18CC5A", 0.07, 0.2, 0.5, emission=0.83)
lowgreen = mat("Unlit green", "044034", 0.05, 0.25, 0.5, 0.13)
rdiode = mat("Red light", "FF7460", 0.02, 0.19, 0.3, emission=2.8)
gdiode = mat("Green light", "94FF60", 0.02, 0.19, 0.3, emission=3.0)


def console():
    plate(200, 546, -10, 397, 255, 29, 32, 10, black)
    plate(200, 543, 1, 394, 250, 21, 32, 7, marine)
    rim(200, 543, 12, 386, 242, 28, 4, 3, 1.2, charcoal)
    for x in [25, 375]:
        for y in [442, 643]:
            bolt(x, y, 13, 9)
    plate(95, 543, 16, 98, 206, 23, 49, 8, black)
    rim(95, 541, 25, 96, 205, 48, 17, 18, 5, marine)
    plate(95, 541, 21, 63, 174, 10, 31, 4, ink)
    disc(269, 542, 15, 99, 17, 5, black)
    disc(269, 542, 27, 95, 16, 4, charcoal)
    disc(269, 542, 35, 89, 10, 4, gold)
    disc(269, 542, 39, 84, 13, 4, ink)
    for j in range(7):
        y = 475 + 22 * j
        length = 12 if j % 3 == 0 else 7
        plate(157, y, 12, length, 4, 4, 2, 1, bronze)
        plate(157, y - 1, 14, length, 2, 2, 1, 0.8, bright)


def bellcap():
    disc(0, 6, 0, 78, 26, 9, rust)
    disc(0, 0, 14, 78, 21, 9, red)
    ring(0, 0, 24, 71, 2.2, 2, 1, ribbon)


def bellmark():
    disc(0, 28, 3, 11, 8, 2, pine)
    disc(0, -34, 5, 7, 8, 2, cream)
    shape(
        0,
        0,
        10,
        [
            (-36, 22),
            (-35, 14),
            (-27, 9),
            (-24, 1),
            (-23, -14),
            (-20, -23),
            (-13, -29),
            (-5, -32),
            (5, -32),
            (13, -29),
            (20, -23),
            (23, -14),
            (24, 1),
            (27, 9),
            (35, 14),
            (36, 22),
        ],
        10,
        3,
        cream,
    )
    plate(0, 19, 12, 73, 10, 11, 5, 3, cream)


def knob():
    disc(0, 0, 0, 24, 16, 4, bronze)
    ball(0, 0, 35, 42, yellow, 0.9)


def lever():
    plate(0, 0, 1, 29, 110, 20, 13, 5, bronze)
    plate(0, 0, 10, 26, 109, 17, 12, 4, lemon)
    plate(-8, 0, 18, 3, 90, 3, 1, 0.7, yellow)


def fuzzy():
    m = mat("Wool", "FFF4DE", 0, 0.81, 0, 0.36, "all")
    random.seed(153)
    for x, y, z, r in [
        (-12, 1, 0, 15),
        (10, 2, 1, 14),
        (0, 4, 1, 13),
        (1, -6, 5, 17),
        (-20, -5, 1, 9),
        (16, 5, 1, 10),
    ]:
        o = ball(x, y, z, r, m, segs=12, rings=6)
        t = B.data.textures.new("Fleece", type="CLOUDS")
        t.noise_scale = 3.3
        t.noise_depth = 2
        dis = o.modifiers.new("Fuzz", "DISPLACE")
        dis.texture = t
        dis.strength = 2.55


group("signal", sign)
group("arm", arm)
group("pivot", pivot)
group("stop", lambda: lamp(redled, rdiode))
group("go", lambda: lamp(greenled, gdiode))
group("redoff", lambda: lamp(lowred, lowred))
group("greenoff", lambda: lamp(lowgreen, lowgreen))
group("console", console)
group("bellcap", bellcap)
group("bellmark", bellmark)
group("knob", knob)
group("lever", lever)
group("puff", fuzzy)
group("star", lambda: star(0, 0, 0, 26, bright))


def trackbar(x, y, u, v, col):
    bar(x, y + 3, 7, u, v + 3, 25, 19, 4, walnut)
    bar(x, y, 19, u, v, 24, 13, 4, col)
    bar(x, y - 8, 24, u, v - 8, 4, 5, 1.4, cream)
    for a, b in [(x, y), (u, v)]:
        bolt(a, b + 1, 26, 6, -35)


def runway():
    plate(200, 338, -28, 398, 674, 32, 36, 12, brown)
    plate(200, 338, -18, 396, 670, 26, 36, 9, wood)
    plate(200, 338, -9, 372, 646, 15, 30, 5, walnut)
    plate(200, 336, -6, 363, 638, 13, 26, 5, pine)
    rim(200, 338, -1, 394, 668, 34, 13, 12, 4, lemon)
    for x in (18, 382):
        for y in (19, 657):
            bolt(x, y, 5.9, 4.8, 38)
    # Curved guides contain each drop.
    for x, y, sg in [(372, 262, 1), (28, 420, -1)]:
        wire(
            x,
            y,
            10,
            [(-sg * 7, -56, 0), (0, -39, 0), (0, 15, 0), (-sg * 3, 42, 0), (-sg * 20, 62, 0)],
            10,
            lemon,
        )
        wire(
            x, y, 19, [(-sg * 7, -56, 0), (0, -39, 0), (0, 15, 0), (-sg * 3, 42, 0), (-sg * 20, 62, 0)], 4, gold
        )
        for u, v in [(-sg * 7, -56), (-sg * 20, 62)]:
            ball(x + u, y + v, 11, 10, lemon)
            bolt(x + u, y + v, 21, 5)
    trackbar(48, 171, 303, 235, turq)
    trackbar(350, 330, 94, 397, blue)
    trackbar(50, 488, 302, 551, turq)
    # Recess housing on top and four sockets in the palette.
    plate(224, 81, 6, 219, 92, 19, 34, 8, walnut)
    plate(224, 78, 17, 217, 89, 18, 34, 6, bronze)
    plate(224, 78, 24, 207, 80, 12, 31, 4, umber)
    plate(144, 598, 6, 234, 87, 26, 40, 8, petrol)
    plate(144, 594, 19, 234, 83, 20, 40, 9, jade)
    for x in [63, 117, 171, 225]:
        disc(x, 594, 29, 25, 5, 2, petrol)
        disc(x, 594, 32, 23, 4, 1.8, ink)
    # Feed mechanism.
    plate(63, 82, 2, 63, 95, 18, 20, 6, walnut)
    plate(63, 82, 10, 56, 92, 14, 17, 4, umber)
    plate(63, 80, 15, 48, 92, 12, 17, 4, ink)
    # Pivot mounts
    disc(291, 156, 8, 25, 17, 4, bronze)
    disc(291, 156, 16, 23, 12, 3, gold)
    disc(198, 278, 7, 33, 16, 5, bronze)
    disc(198, 278, 15, 27, 15, 4, gold)
    for j, x in enumerate([126, 202, 278]):
        y = 415 + 18 * j
        bar(x, 400 - (j * 17), 12, x, y, 8, 9, 3, bronze)
        bolt(x, 400 - j * 17, 18, 5)
        disc(x, y, 19, 11, 9, 3, gold)


def feed():
    for x in [40, 86]:
        plate(x, 78, 8, 9, 91, 13, 4, 2, gold)
        plate(x - 1, 78, 15, 3, 87, 3, 1, 0.6, bright)
    for y in [36, 121]:
        plate(63, y, 18, 66, 15, 17, 5, 4, bronze)
        plate(63, y - 2, 24, 65, 13, 12, 5, 3, gold)
        for x in [40, 86]:
            bolt(x, y - 1, 32, 3.8)


def launch():
    plate(0, 5, 1, 200, 72, 18, 28, 7, rust)
    plate(0, 0, 13, 200, 70, 21, 27, 7, red)
    disc(-42, 0, 25, 25, 7, 2, bronze)
    disc(-42, 0, 29, 22, 5, 2, umber)
    shape(
        35,
        0,
        28,
        [(-6, -24), (6, -24), (6, 5), (19, -7), (27, 1), (0, 26), (-27, 1), (-19, -7), (-6, 5)],
        11,
        2.6,
        cream,
    )


def cup():
    shape(0, 0, 0, [(-50, -15), (50, -15), (41, 36), (33, 42), (-33, 42), (-41, 36)], 31, 8, cobalt)
    plate(0, -16, 15, 111, 19, 17, 8, 4, bronze)
    plate(0, -18, 21, 110, 16, 16, 7, 4, gold)
    plate(0, 39, 14, 75, 10, 13, 5, 2, blue)
    star(0, 14, 23, 22, yellow)


def gate():
    plate(0, 24, 0, 18, 78, 14, 9, 4, ribbon)
    plate(0, 24, 8, 13, 74, 10, 6, 4, red)
    plate(0, 50, 13, 14, 8, 3, 2, 1, cream)
    disc(0, 0, 11, 22, 16, 3, gold)


def paddle():
    for i, m in enumerate([red, lemon, emerald, blue, red, lemon, emerald, blue]):
        a = i * 45
        x = 39 * sin(radians(a))
        y = -39 * cos(radians(a))
        twist(plate(x, y, 0, 24, 55, 16, 11, 4, walnut), a)
        twist(plate(x, y, 9, 23, 55, 17, 10, 5, m), a)
        x = 55 * sin(radians(a))
        y = -55 * cos(radians(a))
        twist(plate(x, y, 17, 18, 4, 2, 2, 0.9, cream), a)
    disc(0, 0, 18, 27, 13, 4, bronze)
    disc(0, 0, 27, 24, 12, 4, gold)


def bell(m):
    bolt(0, 0, 0, 8.7)
    disc(0, 10, 1, 3, 17, 1, gold, "y")
    ball(0, 26, 0, 17, m, 0.89)
    disc(0, 31, 0, 17, 11, 2, m, "y")
    disc(0, 35, 0, 21, 7, 2.7, bright, "y")
    star(0, 23, 15, 6.5, cream)
    disc(0, 11, 0, 8, 4, 1.2, gold, "y")


def marble(m):
    ball(0, 0, 0, 18, m)
    # Small ivory inlays mark rotation; the lighting on top stays fixed.


group("runway", runway)
group("chute", feed)
group("drop", launch)
group("cup", cup)
group("gate", gate)
group("paddle", paddle)
for name, m in [("red", red), ("blue", blue), ("green", emerald), ("yellow", yellow)]:
    group(name + "ball", lambda m=m: marble(m))
    if name != "yellow":
        group(name + "bell", lambda m=m: bell(m))

oak = mat("Smoked oak", "613925", 0.015, 0.5, 0.12, 0.66)
tobacco = mat("Sandalwood", "89512D", 0.015, 0.43, 0.18, 0.73)
goldplate = mat("Wheat", "F3AF35", 0.225, 0.32, 0.24, 0.38)
navy = mat("Seawater", "164550", 0.05, 0.36, 0.25, 0.41)
lightgreen = mat("Apple", "95F65A", 0.02, 0.27, 0.2, 0.32, emission=0.34)


def deck():
    plate(220, 510, -60, 500, 1080, 36, 15, 7, oak)
    plate(220, 510, -25, 438, 1018, 37, 24, 6, tobacco)
    # Oiled wood joint, visible on large displays.
    for x in [2, 438]:
        plate(x, 510, -4, 4, 1008, 12, 2, 1, oak)


def button(active):
    plate(0, 0, 2, 91, 83, 15, 30, 6, umber)
    plate(0, -1, 8, 88, 80, 15, 28, 5, bronze if active else oak)
    plate(0, -4, 14, 83, 75, 12, 25, 5, yellow if active else charcoal)
    plate(0, -5, 19, 78, 70, 14, 23, 5, goldplate if active else marine)
    if active:
        rim(0, -5, 26, 78, 70, 23, 5, 4, 1.8, bright)


def cog():
    disc(0, 0, 0, 30, 10, 4, umber)
    disc(0, 0, 6, 28, 12, 4, bronze)
    disc(0, 0, 13, 25, 10, 3, oak)
    pts = []
    for j in range(8):
        for i, r in [(0, 16), (9, 16), (12, 21), (28, 21), (32, 16)]:
            a = radians(i + 45 * j)
            pts.append((cos(a) * r, sin(a) * r))
    cut(slab(0, 0, 20, pts, 8, 1.4, gold), disc(0, 0, 18, 8, 20, 0, None))
    disc(0, 0, 21, 6, 3, 1, umber)


def status(locked):
    disc(0, 0, 0, 18, 8, 3, bronze)
    disc(0, 0, 4, 16, 6, 2, petrol)
    disc(0, 0, 8, 14, 3, 1, navy)
    col = cream if locked else lightgreen
    dx = 0 if locked else 8
    wire(dx, -2, 11, [(-5, 4), (-5, -3), (0, -7), (5, -3), (5, 2)], 1.9, col)
    plate(0, 4, 12, 17, 11, 5, 3, 1, col)
    disc(0, 3, 15, 2.2, 3, 1, bronze)


def railframe():
    rim(200, 338, -7, 398, 674, 33, 25, 10, 4, marine)
    rim(200, 338, 5, 383, 660, 28, 10, 4, 1.8, gold)


def moon():
    cut(disc(0, 0, 0, 74, 24, 6, cream), disc(29, -27, 0, 62, 90, 1, None))


group("walnut", deck)
group("active", lambda: button(True))
group("idle", lambda: button(False))
group("cog", cog)
group("stud", lambda: bolt(0, 0, 0, 9, -33))
group("locked", lambda: status(True))
group("unlocked", lambda: status(False))
group("trim", railframe)
group("moon", moon)


def clapper():
    disc(0, 22, 0, 2.4, 42, 0.8, gold, "y")
    ball(0, 42, 0, 7.3, bronze)
    ball(0, 42, 2, 6, bright)


group("clapper", clapper)
group("choice", lambda: ring(0, 0, 0, 25, 4, 4, 1.4, cream))
