"""Wrecking Yard. All dimensions are in the crane's 400 x 676 board space."""

from math import cos, pi, sin

from games import coral, ivory, leaf, sky, steel, sun
from kit import (
    ball,
    bar,
    bolt,
    bright,
    bronze,
    cobalt,
    cream,
    disc,
    gold,
    group,
    ink,
    lemon,
    marine,
    mat,
    plate,
    red,
    rim,
    ring,
    shape,
    star,
    teal,
    twist,
    wood,
    yellow,
)

blue = mat("Daylight", "81C9E0", 0, 0.48, 0.1, 0.35)
cloud = mat("Cotton", "E6F6EE", 0, 0.51, 0.12, 0.21)
far = mat("Haze", "68AABC", 0, 0.56, 0.08, 0.32, "y")
near = mat("Docks", "4F8DA3", 0, 0.51, 0.11, 0.4, "y")
grass = mat("Meadow", "61A859", 0, 0.54, 0.1, 0.4)
shade = mat("Hedge", "337F51", 0, 0.53, 0.1, 0.37)
iron = mat("Wrecking ball", "294560", 0.52, 0.27, 0.32, 0.09)
rim_blue = mat("Gunmetal", "364F6A", 0.68, 0.28, 0.15, 0.17)


def landscape():
    plate(200, 338, -46, 400, 676, 18, 34, 5, blue)
    for x, y, k in [(277, 231, 1), (67, 261, 0.7), (362, 310, 0.43)]:
        for u, v, radius in [(-32, 3, 18), (-11, -10, 26), (16, -4, 20), (36, 3, 14)]:
            ball(x + k * u, y + k * v, -35, radius * k, cloud, 0.27)
        ball(x, y + 8 * k, -35, 44 * k, cloud, 0.13).scale.y = 0.27
    for x, y, w, coat in [
        (38, 368, 48, far),
        (107, 325, 47, far),
        (201, 354, 52, far),
        (323, 354, 53, far),
        (67, 404, 45, near),
        (154, 391, 61, near),
        (356, 402, 64, near),
    ]:
        z = -31 if coat == far else -26
        plate(x, (y + 524) / 2, z, w, 524 - y, 5, 5, 1.6, coat)
        plate(x - 3, y - 2, z, w * 0.55, 13, 4, 3, 1.3, coat)
        for u in (-0.2, 0.2):
            for row in range(3):
                plate(x + u * w, y + 17 + 20 * row, z + 3, 9, 12, 2, 2, 0.8, blue if coat == far else far)
    for i, y in enumerate((483, 512)):
        for x in range(44, 400, 78):
            ball(x, y, -20 + 5 * i, 62, grass if i == 0 else shade, 0.1).scale.y = 0.72 if x % 4 else 0.95
    plate(200, 526, -10, 373, 30, 7, 4, 2, shade)


def stripes(x, y, z, w, count):
    plate(x, y, z, w, 18, 7, 6, 2, marine)
    for i in range(count):
        u = x + (i - (count - 1) / 2) * 26
        shape(u, y, z + 4, [(-2, -7), (10, -7), (2, 7), (-10, 7)], 2, 0.6, yellow)


def board():
    landscape()
    rim(200, 338, -10, 400, 676, 34, 58, 16, 5, teal)
    rim(200, 338, 19, 385, 661, 27, 4, 3, 1.4, bright)
    bolt(375, 25, 18, 8, -36)
    # The front edge of the steel rail is the top of the play floor.
    plate(200, 602, 3, 396, 146, 31, 33, 8, wood)
    rim(200, 602, 19, 387, 138, 30, 6, 5, 2, gold)
    stripes(200, 542, 24, 374, 14)
    for x in (24, 376):
        bolt(x, 543, 27, 6)
        bolt(x, 648, 22, 8, 35)
    for x in (79, 200, 321):
        disc(x, 609, 21, 53, 12, 4, bronze)
        disc(x, 609, 28, 50, 10, 4, gold)
        disc(x, 609, 32, 46, 8, 3, ink)


def crane():
    # The trolley runs on a double Warren truss, with the cab on the left.
    for i in range(6):
        x = 125 + i * 41
        y = 54 if i % 2 == 0 else 115
        bar(x, y, -5, x + 41, 169 - y, 16, 10, 3, yellow)
    for y in (54, 115):
        plate(249, y, 2, 278, 18, 16, 7, 3, yellow)
        for x in range(125 if y == 54 else 166, 380, 82):
            bolt(x, y, 10, 5)
    plate(370, 85, 7, 17, 84, 13, 6, 3, lemon)
    plate(339, 136, 6, 75, 37, 25, 8, 3, yellow)
    stripes(339, 136, 20, 72, 2)
    # Cab and open window.
    plate(78, 99, -2, 118, 132, 24, 19, 6, yellow)
    plate(78, 94, 13, 100, 88, 10, 16, 4, marine)
    rim(78, 94, 32, 106, 95, 18, 13, 9, 3, lemon)
    plate(78, 37, 22, 125, 16, 16, 8, 4, red)
    plate(78, 149, 33, 121, 32, 18, 10, 4, yellow)
    for x in (35, 121):
        bolt(x, 149, 42, 6)
    for x in range(56, 105, 11):
        plate(x, 149, 43, 5, 15, 4, 2.5, 1, marine)
    # Red pulley, polished hub and beacon.
    for x in (173, 227):
        disc(x, 104, 15, 15, 12, 4, marine)
        disc(x, 104, 22, 9, 5, 2, gold)
    plate(200, 135, 23, 73, 46, 24, 13, 5, red)
    disc(200, 147, 39, 30, 16, 5, marine)
    disc(200, 147, 50, 25, 12, 4, gold)
    disc(200, 147, 56, 19, 7, 3, red)
    bolt(200, 147, 61, 9, -25)
    plate(291, 30, 12, 32, 28, 22, 14, 6, coral)
    plate(291, 42, 15, 43, 10, 24, 5, 3, marine)


def helmet():
    crown = [(29 * cos(i * pi / 24), -22 * sin(i * pi / 24)) for i in range(25)]
    shape(0, 2, 0, crown, 17, 3, yellow)
    plate(0, -10, 9, 9, 21, 8, 4.5, 2, sun)
    plate(0, 3, 11, 68, 10, 13, 5, 3, yellow)


def cable():
    for i in range(9):
        y = 10 + 20 * i
        rim(0, y, 0, 17, 28, 8, 7, 5, 2, steel)
        plate(0, y + 10, 3, 6, 17, 7, 3, 2, rim_blue)
    ring(0, 185, 1, 15, 7, 11, 3, gold)
    plate(0, 197, 4, 33, 16, 18, 7, 3, bronze)


def weight():
    ball(0, 0, 0, 45, iron)
    disc(0, 0, 36, 30, 10, 3, gold)
    disc(0, 0, 40, 26, 11, 3, red)
    star(0, 0, 47, 20, yellow)


def block(index, coat):
    plate(0, 0, 0, 54, 54, 39, 6, 4, coat)
    rim(0, 0, 19, 43, 43, 6, 3, 2.6, 1, cream)
    if index == 0:
        star(0, 0, 21, 17, ivory)
    elif index == 1:
        ring(0, 0, 21, 13, 6, 5, 2, ivory)
    elif index == 2:
        shape(0, 1, 21, [(0, -16), (15, 11), (-15, 11)], 6, 2, ivory)
    else:
        twist(plate(0, 0, 21, 21, 21, 6, 4, 2, ivory), 45)


def button(index, coat):
    disc(0, 0, 0, 42, 23, 9, coat)
    if index == 0:
        star(0, 0, 15, 28, yellow)
    elif index == 1:
        shape(-2, 0, 15, [(-17, -6), (-6, -6), (18, -22), (18, 22), (-6, 6), (-17, 6)], 10, 3, ivory)
        plate(17, 0, 17, 7, 46, 10, 3, 2, gold)
        ball(-21, 0, 16, 9, red, 0.72)
    else:
        for x, y in [(-12, 12), (12, 12), (0, -12)]:
            plate(x, y, 15, 21, 21, 9, 4, 2, ivory)


def icon():
    plate(0, -26, 3, 63, 11, 10, 4, 2, yellow)
    plate(-11, -15, 5, 6, 19, 8, 3, 2, steel)
    disc(-11, -25, 10, 7, 7, 2, red)
    bolt(-11, -25, 14, 3)
    ball(-11, 5, 7, 19, rim_blue)
    disc(-11, 5, 22, 13, 8, 3, red)
    star(-11, 5, 27, 10, yellow)
    for y, coat in [(17, sky), (-1, leaf)]:
        plate(20, y, 7, 17, 17, 14, 3, 2, coat)


group("yd_board", board)
group("yd_crane", crane)
group("yd_hat", helmet)
group("yd_cable", cable)
group("yd_ball", weight)
group("yd_icon", icon)
for i, coat in enumerate((coral, sky, sun, leaf)):
    group(f"yd_block{i}", lambda i=i, coat=coat: block(i, coat))
for i, coat in enumerate((red, yellow, cobalt)):
    group(f"yd_key{i}", lambda i=i, coat=coat: button(i, coat))
