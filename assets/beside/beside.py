#!/usr/bin/env python3
"""Makes the sheet for what stands beside the track: people on their seats, people who stand, and boards of made-up brands.
`tools/trees/build` runs it, since it packs all sheets into one file.

    assets/beside/beside.py OUT_FILE
    assets/beside/beside.py --check     whether the game knows the letters of the alphabet as they are here

Nothing here is a scan or a font. All of it is drawn from circles, lines and boxes.
"""

import concurrent.futures
import itertools
import math
import os
import re
import sys

os.environ["OPENBLAS_NUM_THREADS"] = "1"

import numpy as np  # noqa: E402

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "trees"))

import sheets  # noqa: E402

SIDE = 2048
# Times as many pixels along each side while drawing.
FINER = 2
# The left half has rows of eight people, and the right half boards. `game/scenery/src/all/sheet.rs` knows the places.
ROWS, IN_ROW, BOARDS = 6, 8, 8
CELL = SIDE // 2 // IN_ROW


class Picture:
    """Linear colours and alpha. x goes to the right from the middle of the lower edge, and y up, in units of its own."""

    def __init__(self, width, height, per_unit):
        self.pixels = np.zeros((height * FINER, width * FINER, 4), np.float32)
        self.per_unit = per_unit * FINER
        down, right = np.mgrid[0:height * FINER, 0:width * FINER].astype(np.float32) + 0.5
        self.x, self.y = (right - width * FINER / 2) / self.per_unit, (height * FINER - down) / self.per_unit

    def lay(self, off, colour, round_by=0.0, light=1.0):
        """What is inside, where `off` is below 0. `round_by` is how far from its edge it curves away from the light."""
        solid = np.clip(0.5 - off * self.per_unit, 0, 1)[..., None]
        shade = light
        if round_by > 0:
            shade = light * (0.55 + 0.45 * np.clip(-off / round_by, 0, 1) ** 0.7)[..., None]
        self.pixels[..., :3] += (np.array(colour, np.float32) * shade - self.pixels[..., :3]) * solid
        self.pixels[..., 3:] += (1 - self.pixels[..., 3:]) * solid

    def line(self, points, half):
        """How far each pixel is outside a line through points. `half` is half its thickness at its start and its end."""
        off = np.full(self.x.shape, 1e9, np.float32)
        steps = max(len(points) - 1, 1)
        low, high = half if isinstance(half, tuple) else (half, half)
        for i, ((x0, y0), (x1, y1)) in enumerate(zip(points, points[1:])):
            size = max((x1 - x0) ** 2 + (y1 - y0) ** 2, 1e-9)
            share = np.clip(((self.x - x0) * (x1 - x0) + (self.y - y0) * (y1 - y0)) / size, 0, 1)
            thick = low + (high - low) * (i + share) / steps
            off = np.minimum(off, np.hypot(self.x - x0 - share * (x1 - x0), self.y - y0 - share * (y1 - y0)) - thick)
        return off

    def oval(self, x, y, wide, high):
        return (np.hypot((self.x - x) / wide, (self.y - y) / high) - 1) * min(wide, high)

    def box(self, x0, y0, x1, y1, corner=0.0):
        dx = np.abs(self.x - (x0 + x1) / 2) - (x1 - x0) / 2 + corner
        dy = np.abs(self.y - (y0 + y1) / 2) - (y1 - y0) / 2 + corner
        return np.hypot(np.maximum(dx, 0), np.maximum(dy, 0)) + np.minimum(np.maximum(dx, dy), 0) - corner

    def finished(self):
        height, width = self.pixels.shape[0] // FINER, self.pixels.shape[1] // FINER
        times = self.pixels.reshape(height, FINER, width, FINER, 4).copy()
        times[..., :3] *= times[..., 3:]
        small = times.mean((1, 3))
        small[..., :3] /= np.maximum(small[..., 3:], 1e-4)
        return small


SKINS = [(0.62, 0.36, 0.25), (0.55, 0.30, 0.20), (0.48, 0.26, 0.16), (0.30, 0.15, 0.08), (0.12, 0.055, 0.03)]
HAIRS = [(0.012, 0.009, 0.008), (0.035, 0.018, 0.010), (0.09, 0.045, 0.02), (0.30, 0.19, 0.08), (0.28, 0.27, 0.26), (0.13, 0.035, 0.012)]
SHIRTS = [(0.70, 0.69, 0.66), (0.66, 0.65, 0.62), (0.018, 0.019, 0.022), (0.022, 0.024, 0.030), (0.020, 0.035, 0.10), (0.10, 0.11, 0.12),
          (0.28, 0.29, 0.30), (0.42, 0.030, 0.025), (0.035, 0.10, 0.33), (0.62, 0.17, 0.02), (0.62, 0.42, 0.05), (0.030, 0.13, 0.075),
          (0.30, 0.42, 0.55), (0.35, 0.27, 0.18), (0.50, 0.22, 0.24)]
TROUSERS = [(0.035, 0.055, 0.12), (0.055, 0.085, 0.17), (0.014, 0.015, 0.018), (0.09, 0.09, 0.095), (0.32, 0.26, 0.17), (0.025, 0.03, 0.035)]
SEAT = (0.030, 0.115, 0.30)


def picked(dice, of):
    return np.array(of[dice.integers(len(of))]) * dice.uniform(0.85, 1.12)


def head(on, dice, x, y, skin, hat=None):
    """Its middle is at (x, y)."""
    hair = picked(dice, HAIRS)
    long = hat is None and dice.random() < 0.35
    if long:
        on.lay(on.line([(x, y + 0.02), (x, y - 0.13)], (0.100, 0.085)), hair, 0.03, 0.8)
    on.lay(on.line([(x, y - 0.16), (x, y - 0.08)], 0.048), skin, 0.03, 0.62)
    if hat is None:
        on.lay(on.oval(x, y + 0.028, 0.088, 0.105), hair, 0.04)
    on.lay(on.oval(x, y - 0.012, 0.072, 0.095), skin, 0.04)
    # Below the brow and the nose, and the mouth. From afar that makes a face.
    if dice.random() < 0.4:
        on.lay(on.box(x - 0.062, y - 0.012, x + 0.062, y + 0.018, 0.012), (0.012, 0.012, 0.014))
    else:
        for side in (-1, 1):
            on.lay(on.oval(x + side * 0.028, y + 0.004, 0.016, 0.009), skin * 0.25)
    on.lay(on.oval(x, y - 0.060, 0.026, 0.008), skin * 0.45)
    if dice.random() < 0.25 and not long:
        on.lay(np.maximum(on.oval(x, y - 0.060, 0.066, 0.055), -on.oval(x, y - 0.045, 0.040, 0.035)), hair, 0.02)
    if hat is not None:
        on.lay(np.maximum(on.oval(x, y + 0.03, 0.084, 0.088), y + 0.030 - on.y), hat, 0.04)
        on.lay(on.oval(x, y + 0.036, 0.092, 0.018), hat * 0.55)
    elif not long:
        on.lay(np.maximum(on.oval(x, y + 0.030, 0.080, 0.080), y + 0.052 - on.y), hair, 0.03, 1.1)


def arm(on, shoulder, elbow, hand, sleeve, skin, is_long):
    on.lay(on.line([elbow, hand], (0.042, 0.032)), sleeve if is_long else skin, 0.03, 0.9)
    on.lay(on.oval(hand[0], hand[1], 0.036, 0.040), skin, 0.03)
    on.lay(on.line([shoulder, elbow], (0.060, 0.050)), sleeve, 0.035, 0.95)


def seat(on, x):
    on.lay(on.box(x - 0.215, 0.42, x + 0.215, 0.84, 0.05), SEAT, 0.03, 0.8)
    on.lay(on.box(x - 0.215, 0.38, x + 0.215, 0.45, 0.03), SEAT, 0.0, 1.25)
    on.lay(on.box(x - 0.02, 0.0, x + 0.02, 0.38), (0.10, 0.10, 0.11))


def shirt(on, dice, x, low, high, colour):
    """With something on it, or a jacket that is open."""
    wide = dice.uniform(0.165, 0.205)
    off = on.line([(x, low + wide * 0.8), (x, high - wide * 0.95)], (wide * dice.uniform(0.9, 1.15), wide))
    off = np.minimum(off, on.line([(x - 0.135, high - 0.075), (x + 0.135, high - 0.075)], 0.065))
    on.lay(off, colour, 0.06)
    kind = dice.random()
    if kind < 0.25:
        on.lay(np.maximum(off + 0.01, on.box(x - 0.09, high - 0.30, x + 0.09, high - 0.17, 0.01)), picked(dice, SHIRTS))
    elif kind < 0.40:
        on.lay(np.maximum(off + 0.004, np.abs(on.x - x) - 0.055), picked(dice, SHIRTS), 0.0, 0.8)
    elif kind < 0.50:
        on.lay(np.maximum(off + 0.004, np.abs(((on.y - low) * 14) % 1 - 0.5) / 14 - 0.012), picked(dice, SHIRTS), 0.0, 0.85)


def sitting(on, dice, x):
    skin, colour, trousers = picked(dice, SKINS), picked(dice, SHIRTS), picked(dice, TROUSERS)
    x += dice.uniform(-0.03, 0.03)
    tall = dice.uniform(-0.05, 0.05)
    lean = dice.uniform(-0.035, 0.035)
    apart = dice.uniform(0.08, 0.14)
    for side in (-1, 1):
        foot = (x + side * apart * dice.uniform(0.7, 1.1), 0.05)
        knee = (x + side * apart, 0.47)
        on.lay(on.line([knee, foot], (0.070, 0.050)), trousers, 0.04, 0.75)
        on.lay(on.oval(foot[0], 0.035, 0.050, 0.040), picked(dice, [(0.5, 0.5, 0.5), (0.02, 0.02, 0.02), (0.08, 0.05, 0.03)]), 0.02)
    shirt(on, dice, x + lean * 0.5, 0.44, 1.02 + tall, colour)
    for side in (-1, 1):
        on.lay(on.line([(x + side * 0.08, 0.53), (x + side * apart, 0.49)], (0.075, 0.082)), trousers, 0.05, 1.05)
    is_long, pose = dice.random() < 0.4, dice.random()
    shoulder, up = 0.185, 0.93 + tall
    ends = []
    for side in (-1, 1):
        if pose < 0.50:  # hands on the lap
            ends.append(((x + side * 0.235, 0.70), (x + side * dice.uniform(0.02, 0.10), 0.58)))
        elif pose < 0.64:  # both up
            ends.append(((x + side * 0.255, 1.06 + tall), (x + side * dice.uniform(0.13, 0.23), 1.34 + tall)))
        elif pose < 0.76:  # one up
            ends.append(((x + side * 0.25, 1.05), (x + side * 0.20, 1.33)) if side > 0 else ((x - 0.235, 0.70), (x - 0.06, 0.58)))
        elif pose < 0.88:  # with a phone in front of the face, or clapping
            ends.append(((x + side * 0.22, 0.78), (x + side * 0.045, 1.03 + tall)))
        else:
            ends.append(((x + side * 0.235, 0.74), (x + side * 0.035, 0.82)))
    has_hat = dice.random() < 0.45
    head(on, dice, x + lean, 1.165 + tall, skin, picked(dice, SHIRTS) if has_hat else None)
    for side, (elbow, hand) in zip((-1, 1), ends):
        arm(on, (x + side * shoulder, up), elbow, hand, colour * 0.95, skin, is_long)
    if 0.76 <= pose < 0.88:
        on.lay(on.box(x - 0.055, 1.03 + tall, x + 0.055, 1.09 + tall, 0.008), (0.015, 0.015, 0.018))


def standing(on, dice, x, kind):
    """0 a marshal, 1 one with a flag, 2 a photographer, 3 a mechanic, and 4 anybody."""
    skin = picked(dice, SKINS)
    suit, trousers = {
        0: ((0.72, 0.13, 0.010), (0.72, 0.13, 0.010)), 1: ((0.72, 0.13, 0.010), (0.72, 0.13, 0.010)),
        2: ((0.45, 0.42, 0.05), (0.05, 0.055, 0.06)), 3: ((0.025, 0.07, 0.20), (0.025, 0.07, 0.20)),
        4: (picked(dice, SHIRTS), picked(dice, TROUSERS)),
    }[kind]
    suit, trousers = np.array(suit) * dice.uniform(0.9, 1.05), np.array(trousers)
    for side in (-1, 1):
        on.lay(on.oval(x + side * 0.105, 0.035, 0.055, 0.036), (0.02, 0.02, 0.022), 0.02)
        on.lay(on.line([(x + side * 0.075, 0.90), (x + side * 0.085, 0.48), (x + side * 0.095, 0.08)], (0.090, 0.055)), trousers, 0.05)
    off = on.line([(x, 1.00), (x, 1.32)], (0.145, 0.165))
    off = np.minimum(off, on.line([(x - 0.135, 1.42), (x + 0.135, 1.42)], 0.062))
    on.lay(off, suit, 0.06)
    if kind < 3:  # stripes that shine
        for y in (1.06, 1.17):
            on.lay(np.maximum(off + 0.003, np.abs(on.y - y) - 0.018), (0.62, 0.64, 0.60))
    if kind == 3:
        on.lay(np.maximum(off + 0.003, np.abs(on.y - 1.27) - 0.05), (0.62, 0.62, 0.60))
    hat = [np.array((0.70, 0.70, 0.68)), np.array((0.70, 0.70, 0.68)), None, np.array((0.025, 0.07, 0.20)), None][kind]
    head(on, dice, x, 1.63, skin, hat)
    ends = {
        0: [((-0.25, 1.17), (-0.10, 1.05)), ((0.25, 1.17), (0.10, 1.05))],
        1: [((-0.25, 1.17), (-0.20, 0.93)), ((0.24, 1.22), (0.20, 1.42))],
        2: [((-0.24, 1.25), (-0.06, 1.52)), ((0.24, 1.25), (0.07, 1.50))],
        3: [((-0.25, 1.17), (-0.10, 1.22)), ((0.25, 1.17), (0.08, 1.20))],
        4: [((-0.24, 1.15), (-0.20, 0.90)), ((0.24, 1.15), (0.18, 0.92))],
    }[kind]
    for side, (elbow, hand) in zip((-1, 1), ends):
        arm(on, (x + side * 0.185, 1.40), (x + elbow[0], elbow[1]), (x + hand[0], hand[1]), suit * 0.95, skin, kind != 4)
    if kind == 1:
        on.lay(on.line([(x + 0.20, 1.36), (x + 0.20, 1.86)], 0.010), (0.3, 0.3, 0.3))
        on.lay(on.box(x + 0.21, 1.58, x + 0.345, 1.85), (0.78, 0.56, 0.01), 0.0)
    if kind == 2:
        on.lay(on.box(x - 0.07, 1.54, x + 0.07, 1.64, 0.02), (0.02, 0.02, 0.022))
        on.lay(on.oval(x, 1.585, 0.052, 0.052), (0.55, 0.55, 0.53), 0.02)
        on.lay(on.oval(x, 1.585, 0.036, 0.036), (0.015, 0.02, 0.035))


STANDING = [0, 1, 2, 3, 0, 4, 3, 4]
# Of a row of seats and of a row of people who stand, in m.
SITS, STANDS = 4.4, 5.8


def row(number):
    dice = np.random.default_rng([77, number])
    width, height = SIDE // 2, SIDE // ROWS
    if number == ROWS - 1:
        on = Picture(width, height, width / STANDS)
        for i, kind in enumerate(STANDING):
            standing(on, dice, ((i + 0.5) / IN_ROW - 0.5) * STANDS, kind)
    else:
        on = Picture(width, height, width / SITS)
        for i in range(IN_ROW):
            seat(on, ((i + 0.5) / IN_ROW - 0.5) * SITS)
        for i in range(IN_ROW):
            if dice.random() < 0.88:
                sitting(on, dice, ((i + 0.5) / IN_ROW - 0.5) * SITS)
    return on.finished()


# ---- Boards ----------------------------------------------------------------------------------

C = 0.17  # how much a corner is cut
W = 0.60
ROUND = [(C, 0), (W - C, 0), (W, C), (W, 1 - C), (W - C, 1), (C, 1), (0, 1 - C), (0, C), (C, 0)]
BOWL = [(0, 1), (W - C, 1), (W, 1 - C), (W, 0.52 + C), (W - C, 0.50), (0, 0.50)]
DOTS = [[(0.17, 1.03), (0.17, 1.03)], [(0.43, 1.03), (0.43, 1.03)]]
# Lines through points, on capitals that are 1 high, and how wide each letter is.
LETTERS = {
    "A": ([[(0, 0), (0, 0.72), (0.30, 1), (W, 0.72), (W, 0)], [(0, 0.38), (W, 0.38)]], W),
    "B": ([[(0, 0), (0, 1), (W - C, 1), (W - 0.03, 1 - C + 0.02), (W - 0.03, 0.66), (W - C, 0.52), (0, 0.52)],
           [(W - C, 0.52), (W, 0.37), (W, C), (W - C, 0), (0, 0)]], W),
    "C": ([[(W, 0.80), (W, 1 - C), (W - C, 1), (C, 1), (0, 1 - C), (0, C), (C, 0), (W - C, 0), (W, C), (W, 0.20)]], W),
    "D": ([[(0, 0), (0, 1), (W - C, 1), (W, 1 - C), (W, C), (W - C, 0), (0, 0)]], W),
    "E": ([[(0.54, 1), (0, 1), (0, 0), (0.54, 0)], [(0, 0.51), (0.46, 0.51)]], 0.54),
    "F": ([[(0.54, 1), (0, 1), (0, 0)], [(0, 0.50), (0.46, 0.50)]], 0.52),
    "G": ([[(W, 0.80), (W, 1 - C), (W - C, 1), (C, 1), (0, 1 - C), (0, C), (C, 0), (W - C, 0), (W, C), (W, 0.48), (0.34, 0.48)]], W),
    "H": ([[(0, 0), (0, 1)], [(W, 0), (W, 1)], [(0, 0.51), (W, 0.51)]], W),
    "I": ([[(0, 0), (0, 1)]], 0.0),
    "J": ([[(0.44, 1), (0.44, C), (0.44 - C, 0), (C, 0), (0, C), (0, 0.24)]], 0.44),
    "K": ([[(0, 0), (0, 1)], [(W, 1), (0.05, 0.47), (W, 0)]], W),
    "L": ([[(0, 1), (0, 0), (0.50, 0)]], 0.50),
    "M": ([[(0, 0), (0, 1), (0.38, 0.45), (0.76, 1), (0.76, 0)]], 0.76),
    "N": ([[(0, 0), (0, 1), (W, 0), (W, 1)]], W),
    "O": ([ROUND], W),
    "Ä": ([[(0, 0), (0, 0.56), (0.30, 0.80), (W, 0.56), (W, 0)], [(0, 0.30), (W, 0.30)]] + DOTS, W),
    "Ö": ([[(x, y * 0.80) for x, y in ROUND]] + DOTS, W),
    "Ü": ([[(0, 0.80), (0, C), (C, 0), (W - C, 0), (W, C), (W, 0.80)]] + DOTS, W),
    "P": ([[(0, 0)] + BOWL], W),
    "Q": ([ROUND, [(0.36, 0.26), (W, 0)]], W),
    "R": ([[(0, 0)] + BOWL, [(0.27, 0.50), (W, 0)]], W),
    "S": ([[(W, 0.82), (W, 1 - C), (W - C, 1), (C, 1), (0, 1 - C), (0, 0.62), (0.12, 0.52), (W - 0.12, 0.48), (W, 0.38), (W, C), (W - C, 0),
            (C, 0), (0, C), (0, 0.18)]], W),
    "T": ([[(0, 1), (W, 1)], [(0.30, 1), (0.30, 0)]], W),
    "U": ([[(0, 1), (0, C), (C, 0), (W - C, 0), (W, C), (W, 1)]], W),
    "V": ([[(0, 1), (0.30, 0), (W, 1)]], W),
    "W": ([[(0, 1), (0.16, 0), (0.42, 0.62), (0.68, 0), (0.84, 1)]], 0.84),
    "X": ([[(0, 0), (W, 1)], [(0, 1), (W, 0)]], W),
    "Y": ([[(0, 1), (0.30, 0.48), (W, 1)], [(0.30, 0.48), (0.30, 0)]], W),
    "Z": ([[(0, 1), (W, 1), (0, 0), (W, 0)]], W),
    " ": ([], 0.25),
}


def width_of(text, stroke):
    return sum(LETTERS[letter][1] + stroke + 0.17 for letter in text) - 0.17


def write(on, text, x, y, high, colour, stroke=0.19, slant=0.18):
    """`x` is its middle, and `y` below it. `stroke` is by its height."""
    at = -width_of(text, stroke) / 2 + stroke / 2
    # On letters that are 1 high, between the middles of their strokes.
    size = high / (1 + stroke)
    kept = on.x, on.y
    on.x, on.y = (kept[0] - x - slant * (kept[1] - y - high / 2)) / size, (kept[1] - y) / size - stroke / 2
    off = np.full(on.x.shape, 1e9, np.float32)
    for letter in text:
        lines, wide = LETTERS[letter]
        for line in lines:
            off = np.minimum(off, on.line([(at + px, py) for px, py in line], stroke / 2))
        at += wide + stroke + 0.17
    on.x, on.y = kept
    on.lay(off * size, colour)


WHITE, BLACK = (0.80, 0.80, 0.78), (0.012, 0.013, 0.016)
BLUE = (0.014, 0.065, 0.20)

# In place of the seventh board: what the game puts a track's name together from, in two rows. Each letter has half a gap on
# both sides. After the last one there is white, for the line at a name's foot. All around there is a margin of blue, or
# the neighbours on the sheet would get into the letters, most of all in its smaller copies for the distance.
# `game/scenery/src/all/names.rs` knows the letters, their widths and all these numbers, and `--check` compares them.
ALPHABET = ("ABCDEFGHIJKLMNO ", "PQRSTUVWXYZÄÖÜ")
PIXELS, STROKE, GAP, BELOW = 68, 0.19, 0.17, 0.16  # for a letter that is 1 high
MARGIN, ROW = 16, 112  # in pixels


def alphabet():
    on = Picture(SIDE // 2, SIDE // BOARDS, PIXELS)
    on.lay(on.box(-99, -99, 99, 99), BLUE)
    for row, letters in enumerate(ALPHABET):
        at = (MARGIN - SIDE / 4) / PIXELS
        for letter in letters:
            wide = LETTERS[letter][1] + STROKE + GAP
            write(on, letter, at + wide / 2, (MARGIN + (1 - row) * ROW) / PIXELS + BELOW, 1 + STROKE, WHITE, STROKE, 0)
            at += wide
    on.lay(on.box(at + MARGIN / PIXELS, -1, 99, (MARGIN + ROW) / PIXELS), WHITE)
    return on.finished()


def board(number):
    """4 by 1 m."""
    if number == 6:
        return alphabet()
    on = Picture(SIDE // 2, SIDE // BOARDS, SIDE / 2 / 4)
    whole = on.box(-3, -1, 3, 2)
    if number == 0:
        on.lay(whole, (0.72, 0.50, 0.010))
        write(on, "GUMMIBERT", -0.33, 0.29, 0.43, BLACK, 0.21)
        for i in range(3):  # a tyre's marks
            on.lay(on.line([(1.35 + 0.2 * i, 0.22), (1.52 + 0.2 * i, 0.78)], 0.055), BLACK)
        write(on, "REIFEN", 1.52, 0.05, 0.09, BLACK)
    elif number == 1:
        on.lay(whole, (0.48, 0.012, 0.014))
        write(on, "STEHDICHEIN", 0.31, 0.38, 0.39, WHITE, 0.20)
        write(on, "BREMSEN", 0.31, 0.14, 0.15, WHITE)
        disc = on.oval(-1.60, 0.5, 0.30, 0.30)
        on.lay(disc, WHITE)
        on.lay(on.oval(-1.60, 0.5, 0.14, 0.14), (0.48, 0.012, 0.014))
        for i in range(8):
            on.lay(on.oval(-1.60 + 0.22 * math.cos(i * math.pi / 4), 0.5 + 0.22 * math.sin(i * math.pi / 4), 0.026, 0.026), (0.48, 0.012, 0.014))
    elif number == 2:
        on.lay(whole, (0.008, 0.12, 0.075))
        write(on, "SCHMIERULIN", -0.25, 0.38, 0.40, (0.75, 0.55, 0.03), 0.20)
        write(on, "MOTORÖL", -0.25, 0.14, 0.15, (0.75, 0.55, 0.03))
        # A drop.
        on.lay(np.minimum(on.oval(1.67, 0.37, 0.19, 0.19), on.line([(1.67, 0.42), (1.67, 0.84)], (0.165, 0.0))), (0.75, 0.55, 0.03))
        on.lay(on.oval(1.61, 0.35, 0.05, 0.08), (0.80, 0.72, 0.30))
    elif number == 3:
        on.lay(whole, WHITE)
        on.lay(on.y - 0.20, (0.010, 0.05, 0.30))
        write(on, "ZAPFLUST", 0, 0.33, 0.52, (0.010, 0.05, 0.30), 0.21)
        write(on, "TANKSTELLEN", 0, 0.045, 0.11, WHITE)
    elif number == 4:
        on.lay(whole, (0.55, 0.62, 0.02))
        for x, y, size in ((-1.75, 0.3, 0.16), (-1.5, 0.72, 0.10), (-1.3, 0.35, 0.07), (1.72, 0.7, 0.15), (1.45, 0.3, 0.09), (1.75, 0.25, 0.06)):
            on.lay(on.oval(x, y, size, size), WHITE)
        write(on, "SPRITZIG", 0, 0.30, 0.48, (0.02, 0.16, 0.03), 0.21)
        write(on, "LIMONADE", 0, 0.09, 0.13, (0.02, 0.16, 0.03))
    elif number == 5:
        on.lay(whole, (0.020, 0.022, 0.028))
        write(on, "RADIO", -1.52, 0.40, 0.17, (0.60, 0.62, 0.62))
        write(on, "WALDKAUZ", 0.42, 0.28, 0.44, (0.05, 0.42, 0.62), 0.20)
    else:
        on.lay(whole, (0.72, 0.135, 0.008))
        write(on, "TRAILBRAKE", 0, 0.24, 0.52, WHITE, 0.20)
        on.lay(on.box(-2, 0, 2, 0.08), BLACK)
    return on.finished()


def check():
    """The widths and numbers of `names.rs`, which would cut the letters elsewhere if they were others."""
    text = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../../game/scenery/src/all/names.rs"), encoding="utf-8").read()
    there = [(letter, float(wide)) for letter, wide in re.findall(r"\('(.)', ([\d.]+)\)", text.split("const LETTERS")[1].split("];")[0])]
    here = [(letter, LETTERS[letter][1]) for row in ALPHABET for letter in row]
    numbers = {"IN_ROW": len(ALPHABET[0]), "STROKE": STROKE, "GAP": GAP, "PIXELS": PIXELS, "BELOW": BELOW, "MARGIN": MARGIN, "ROW": ROW}
    wrong = [f"{a} in beside.py and {b} in names.rs" for a, b in itertools.zip_longest(here, there) if a != b]
    for name, value in numbers.items():
        found = re.search(rf"^const {name}: \w+ = ([\d.]+);", text, re.M)
        if not found or float(found[1]) != value:
            wrong.append(f"{name} is {value} in beside.py and {found and found[1]} in names.rs")
    if wrong:
        sys.exit("beside: the game would cut the letters wrongly: " + "; ".join(wrong))
    print("beside: the game knows the letters")


def main():
    if sys.argv[1] == "--check":
        return check()
    sheet = np.zeros((SIDE, SIDE, 4), np.float32)
    half, high = SIDE // 2, SIDE // ROWS
    with concurrent.futures.ProcessPoolExecutor(8) as pool:
        rows, boards = pool.map(row, range(ROWS)), pool.map(board, range(BOARDS))
        for i, found in enumerate(rows):
            sheet[i * high:(i + 1) * high, :half] = found
        for i, found in enumerate(boards):
            sheet[i * SIDE // BOARDS:(i + 1) * SIDE // BOARDS, half:] = found
    sheets.write(sys.argv[1], sheet)


if __name__ == "__main__":
    main()
