"""The shapes of trees: a trunk, limbs, and flat pictures of branches. x is ahead, y left and z up, from the foot, in m."""

import math

import numpy as np

import sheets

# Of a corner: position, normal, place on the sheet, colour, how much of the sky it sees, whether it is bark, the sheet.
WIDTH = 14
UP = np.array([0.0, 0.0, 1.0])
# So much of a picture's edge stays out, or what is next to it would show from afar.
EDGE = 0.004


def unit(v):
    return v / max(np.linalg.norm(v), 1e-9)


class Shape:
    def __init__(self):
        self.corners, self.triangles = [], []

    def corner(self, at, normal, place, colour, open_, is_bark=False, sheet=0):
        self.corners.append([*at, *unit(normal), *place, *colour, min(max(open_, 0.0), 1.0), float(is_bark), float(sheet)])
        return len(self.corners) - 1

    def finished(self):
        return np.array(self.corners, np.float64), np.array(self.triangles, np.int64).reshape(-1, 3)


def spot(name, u, v):
    """A place on a picture of the first sheet: u from left to right and v from its lower edge up."""
    left, top, right, bottom = (part / 4 for part in sheets.PLACES[name])
    u, v = min(max(u, 0.0), 1.0), min(max(v, 0.0), 1.0)
    return left + EDGE + (right - left - 2 * EDGE) * u, bottom - EDGE - (bottom - top - 2 * EDGE) * v


def pole(shape, points, radii, sides, name, colour, opens, turns=1.0):
    """A trunk or a limb through points."""
    rings = []
    points = [np.array(point, float) for point in points]
    along = 0.0
    for i, (point, radius) in enumerate(zip(points, radii)):
        ahead = unit(points[min(i + 1, len(points) - 1)] - points[max(i - 1, 0)])
        right = unit(np.cross(ahead, [1.0, 0.0, 0.0] if abs(ahead[0]) < 0.8 else [0.0, 1.0, 0.0]))
        up = np.cross(ahead, right)
        along += np.linalg.norm(point - points[i - 1]) if i else 0.0
        ring = []
        for j in range(sides + 1):
            angle = math.tau * j / sides
            out = right * math.cos(angle) + up * math.sin(angle)
            # There and back, since the picture's two sides don't meet.
            u = 1 - abs(2 * j / sides * turns % 2 - 1)
            ring.append(shape.corner(point + out * radius, out, spot(name, u, min(along / 9.0, 1.0)), colour, opens[i], True))
        rings.append(ring)
    for low, high in zip(rings, rings[1:]):
        for j in range(sides):
            shape.triangles += [[low[j], high[j + 1], low[j + 1]], [low[j], high[j], high[j + 1]]]


def card(shape, name, foot, ahead, across, long, wide, normals, colour, opens, bend=0.0, fold=0.0, steps=1):
    """A picture of a branch from its foot. It bends down by `bend` m at its end, and its two halves hang by `fold` m.
    `normals` is a function of a point."""
    ahead, across = unit(ahead), unit(across)
    down = -unit(np.cross(ahead, across)) * (1 if np.cross(ahead, across)[2] >= 0 else -1)
    sides = [0.0, 0.5, 1.0] if fold else [0.0, 1.0]
    rows = []
    for i in range(steps + 1):
        v = i / steps
        row = []
        for u in sides:
            at = foot + ahead * (long * v) + across * (wide * (u - 0.5)) + down * (bend * v * v + fold * abs(2 * u - 1) * min(1.0, 2 * v))
            row.append(shape.corner(at, normals(at), spot(name, u, v), colour, opens(at) if callable(opens) else opens))
        rows.append(row)
    for low, high in zip(rows, rows[1:]):
        for j in range(len(sides) - 1):
            shape.triangles += [[low[j], low[j + 1], high[j + 1]], [low[j], high[j + 1], high[j]]]


def turned(angle, slope=0.0):
    """A direction by its angle from ahead to the left and how far it rises, in rad."""
    return np.array([math.cos(angle) * math.cos(slope), math.sin(angle) * math.cos(slope), math.sin(slope)])


class Kind:
    """A kind of tree. `near` and `middle` give a `Shape`."""

    def __init__(self, seed, height):
        self.seed, self.height = seed, height

    def dice(self, use):
        return np.random.default_rng([self.seed, use])


class Spruce(Kind):
    bark, leaf = (0.095, 0.070, 0.052), np.array([0.022, 0.058, 0.026])

    def __init__(self, seed, height, reach, from_):
        super().__init__(seed, height)
        self.reach, self.from_ = reach, from_

    def boughs(self, shape, whorls, count, wider, steps, is_near):
        dice = self.dice(1 if is_near else 2)
        crown = self.height - self.from_
        angle = 0.0
        for i in range(whorls):
            share = (i + 0.35) / whorls
            share = 1 - (1 - share) ** 1.12
            radius = self.reach * (1 - share) ** 0.82 + 0.16
            here = max(3, int(round(count * (0.55 + 0.45 * (1 - share)))))
            for j in range(here):
                angle += math.tau / here
                turn = angle + dice.uniform(-0.25, 0.25)
                z = self.from_ + crown * share + dice.uniform(-0.5, 0.5) * crown / whorls
                long = radius * dice.uniform(0.82, 1.14)
                slope = math.radians(-20 + 52 * share ** 1.6 + dice.uniform(-7, 7))
                foot = np.array([0.0, 0.0, z])
                roll = dice.uniform(-0.45, 0.45)
                ahead = turned(turn, slope)
                level = np.array([-math.sin(turn), math.cos(turn), 0.0])
                across = level * math.cos(roll) + np.cross(ahead, level) * math.sin(roll)
                colour = self.leaf * dice.uniform(0.82, 1.2)

                def normals(at, turn=turn):
                    return turned(turn, 0.0) * 0.75 + UP * 0.8 + np.array([at[0], at[1], 0.0]) * 0.15

                def opens(at, radius=radius, share=share):
                    out = min(1.0, math.hypot(at[0], at[1]) / radius)
                    return (0.22 + 0.68 * out ** 1.4) * (0.72 + 0.28 * share)

                card(shape, f"bough {dice.integers(2)}", foot, ahead, across, long, min(long * 0.62, 1.35) * wider, normals, colour, opens,
                     bend=0.16 * long, fold=0.10 * long if is_near else 0.0, steps=steps)
                # Twigs hang below it, or it would be a mere line from the side.
                hang = math.radians(dice.uniform(62, 84)) * dice.choice([-1, 1])
                card(shape, f"bough {dice.integers(2)}", foot - UP * 0.10 * long, ahead, level * math.cos(hang) + np.cross(ahead, level) * math.sin(hang),
                     long * 0.96, min(long * 0.55, 1.1) * wider, normals, colour * 0.92, opens, bend=0.14 * long, steps=min(steps, 1 + int(share < 0.5)))
            angle += 0.9

    def trunk(self, shape, sides):
        tall = self.height * 0.96
        pole(shape, [(0, 0, -0.4), (0, 0, self.from_ + 0.6), (0, 0, tall)], [self.height * 0.0165, self.height * 0.0135, 0.012],
             sides, "bark spruce", self.bark, [0.6, 0.35, 0.5])
        # The top, which stands up.
        for i in range(2 if sides < 6 else 3):
            card(shape, "bough 0", np.array([0, 0, self.height - 1.15]), UP, turned(math.pi * i / 3 + 0.2), 1.2, 0.42, lambda at: UP + turned(i),
                 self.leaf, 0.95)

    def near(self):
        shape = Shape()
        self.trunk(shape, 7)
        self.boughs(shape, 27, 7, 1.0, 2, True)
        return shape

    def middle(self):
        shape = Shape()
        self.trunk(shape, 3)
        self.boughs(shape, 23, 4, 1.75, 1, False)
        return shape


class Pine(Kind):
    """Bare below, with clumps at the ends of a few limbs."""

    bark, leaf = (0.170, 0.095, 0.055), np.array([0.034, 0.066, 0.030])

    def __init__(self, seed, height, reach, limbs):
        super().__init__(seed, height)
        self.reach, self.limbs = reach, limbs

    def tree(self, sides, tufts, size, is_near):
        shape = Shape()
        dice = self.dice(1)
        tall = self.height * 0.95
        lean = np.array([dice.uniform(-0.5, 0.5), dice.uniform(-0.5, 0.5), 0.0])
        spine = [np.array([0, 0, -0.4]), np.array([0, 0, tall * 0.35]) + lean * 0.3, np.array([0, 0, tall * 0.7]) + lean, np.array([0, 0, tall]) + lean * 0.6]
        thick = self.height * 0.017
        pole(shape, spine, [thick, thick * 0.78, thick * 0.55, 0.03], sides, "bark pine", self.bark, [0.7, 0.75, 0.5, 0.5])
        clumps = [(spine[3] + UP * 0.15, 1.1)]
        for i in range(self.limbs):
            share = (i + 0.5) / self.limbs
            z = self.height * (0.50 + 0.42 * share)
            at = min(max((z / tall - 0.35) / 0.35, 0.0), 1.0)
            foot = spine[1] + (spine[2] - spine[1]) * at if z < tall * 0.7 else spine[2] + (spine[3] - spine[2]) * ((z / tall - 0.7) / 0.3)
            turn = i * 2.4 + dice.uniform(-0.4, 0.4)
            long = self.reach * (1 - 0.62 * share ** 1.5) * dice.uniform(0.75, 1.1) * (0.72 + 0.28 * min(1.0, 3 * share))
            rise = dice.uniform(0.05, 0.40) + 0.35 * share
            end = foot + turned(turn, rise) * long
            middle = (foot + end) / 2 - UP * 0.08 * long
            if is_near:
                pole(shape, [foot, middle, end], [0.055, 0.04, 0.015], 3, "bark pine", self.bark, [0.35, 0.45, 0.55])
            clumps += [(end, 1.0), (middle + (end - middle) * 0.35 + turned(turn + 1.2) * 0.35 * dice.choice([-1, 1]), 0.85)]
        centre = np.array([0, 0, self.height * 0.70]) + lean * 0.8
        spread = np.array([self.reach, self.reach, self.height * 0.30])
        dice = self.dice(2 if is_near else 3)
        for middle, scale in clumps:
            for j in range(tufts):
                turn = math.tau * (j + dice.uniform(-0.25, 0.25)) / tufts
                slope = dice.uniform(-0.25, 0.85)
                ahead = turned(turn, slope)
                across = np.cross(UP, ahead) * math.cos(0.6) + UP * math.sin(dice.uniform(-0.9, 0.9))
                long = size * scale * dice.uniform(0.85, 1.15)
                normals = lambda at, middle=middle: unit(at - middle) * 0.7 + unit((at - centre) / spread) * 0.5 + UP * 0.5
                opens = lambda at: 0.35 + 0.60 * min(1.0, np.linalg.norm((at - centre) / spread)) ** 2 * (0.75 + 0.25 * min(1.0, max(0.0, (at[2] - centre[2]) / spread[2] + 0.6)))
                card(shape, f"tuft {dice.integers(2)}", middle - ahead * 0.18 * long, ahead, across, long, long * 1.05, normals,
                     self.leaf * dice.uniform(0.82, 1.2), opens, bend=0.1)
        return shape

    def near(self):
        return self.tree(8, 9, 1.05, True)

    def middle(self):
        return self.tree(4, 5, 1.45, False)


class Broad(Kind):
    """A trunk with limbs, below a crown of lumps."""

    def __init__(self, seed, height, reach, from_, lumps, leaf, bark, name):
        super().__init__(seed, height)
        self.reach, self.from_, self.lumps, self.leaf, self.bark, self.name = reach, from_, lumps, np.array(leaf), bark, name

    def tree(self, sides, cards, size, is_near):
        shape = Shape()
        dice = self.dice(1)
        crown = self.height - self.from_
        centre = np.array([0, 0, self.from_ + 0.52 * crown])
        fork = self.from_ + 0.22 * crown
        thick = self.height * 0.024
        lean = np.array([dice.uniform(-0.3, 0.3), dice.uniform(-0.3, 0.3), 0.0])
        pole(shape, [(0, 0, -0.4), lean * 0.5 + UP * fork * 0.55, lean + UP * fork, lean * 1.5 + UP * (self.from_ + 0.8 * crown)],
             [thick * 1.25, thick, thick * 0.8, 0.03], sides, f"bark {self.name}", self.bark, [0.55, 0.6, 0.35, 0.3])
        balls = [(centre + UP * 0.12 * crown, 0.62 * self.reach)]
        for i in range(self.lumps):
            turn, high = i * 2.4 + dice.uniform(-0.35, 0.35), -0.62 + 1.42 * (i + 0.5) / self.lumps
            wide = math.sqrt(max(0.05, 1 - high * high)) * dice.uniform(0.50, 0.70)
            at = centre + np.array([math.cos(turn) * wide * self.reach, math.sin(turn) * wide * self.reach, high * 0.36 * crown])
            balls.append((at, self.reach * dice.uniform(0.40, 0.54) * (0.72 + 0.28 * math.sqrt(max(0.0, 1 - high * high)))))
            if is_near and i % 2 == 0:
                foot = lean + UP * (fork * dice.uniform(0.82, 1.1))
                pole(shape, [foot, (foot + at) / 2 - UP * 0.15, at], [thick * 0.45, thick * 0.3, 0.02], 4, f"bark {self.name}", self.bark, [0.35, 0.3, 0.25])
        spread = np.array([self.reach, self.reach, 0.5 * crown])
        dice = self.dice(2 if is_near else 3)
        weights = np.array([radius ** 2 for _, radius in balls])
        opens = lambda at: (0.25 + 0.75 * min(1.0, np.linalg.norm((at - centre) / spread)) ** 1.8) * (0.70 + 0.30 * min(1.0, max(0.0, 0.6 + 0.5 * (at[2] - centre[2]) / spread[2])))
        for number, (middle, radius) in enumerate(balls):
            count = max(3, int(round(cards * weights[number] / weights.sum())))
            for j in range(count):
                # Evenly over the ball.
                high = 1 - 2 * (j + 0.5) / count
                turn = j * 2.39996 + number + dice.uniform(-0.2, 0.2)
                out = np.array([math.cos(turn) * math.sqrt(1 - high * high), math.sin(turn) * math.sqrt(1 - high * high), high])
                at = middle + out * radius * dice.uniform(0.72, 1.0)
                if np.linalg.norm((at - centre) / spread) < 0.45:
                    continue
                # The branch grows outwards, and leans to one side, so that one sees its face from most directions.
                ahead = unit(out + UP * 0.35 + dice.normal(0, 0.55, 3))
                across = np.cross(ahead, dice.normal(0, 1, 3) + out * 0.8)
                long = size * dice.uniform(0.8, 1.2)
                normals = lambda at, middle=middle: unit(at - middle) * 0.6 + unit((at - centre) / spread) * 0.7 + UP * 0.25
                card(shape, f"{self.name} {dice.integers(2)}", at - ahead * long * 0.5, ahead, across, long, long, normals,
                     self.leaf * dice.uniform(0.82, 1.22), opens, bend=0.12 * long)
        return shape

    def near(self):
        return self.tree(9, 620, 1.05, True)

    def middle(self):
        return self.tree(4, 175, 1.85, False)


class Bush(Kind):
    leaf = np.array([0.052, 0.110, 0.024])

    def tree(self, cards, size):
        shape = Shape()
        dice = self.dice(1)
        middle = UP * 0.25 * self.height
        spread = np.array([self.height * 0.75, self.height * 0.75, self.height * 0.8])
        for j in range(cards):
            high = (j + 0.5) / cards
            turn = j * 2.39996
            out = np.array([math.cos(turn) * math.sqrt(1 - high * high), math.sin(turn) * math.sqrt(1 - high * high), high])
            at = middle + out * spread * dice.uniform(0.45, 0.95)
            ahead = unit(out * 0.7 + UP * 0.7 + dice.normal(0, 0.35, 3))
            across = np.cross(ahead, dice.normal(0, 1, 3) + out)
            long = size * dice.uniform(0.8, 1.2)
            card(shape, f"beech {dice.integers(2)}", at - ahead * long * 0.6, ahead, across, long, long, lambda at: (at - middle) + UP * 0.6,
                 self.leaf * dice.uniform(0.8, 1.2), 0.35 + 0.6 * high, bend=0.1)
        return shape

    def near(self):
        return self.tree(60, 0.95)

    def middle(self):
        return self.tree(20, 1.55)


class Fern(Kind):
    leaf = np.array([0.050, 0.105, 0.022])

    def tree(self, fronds, steps):
        shape = Shape()
        dice = self.dice(1)
        for j in range(fronds):
            turn = math.tau * j / fronds + dice.uniform(-0.2, 0.2)
            long = self.height * dice.uniform(1.0, 1.4)
            card(shape, f"fern {dice.integers(3)}", np.zeros(3), turned(turn, dice.uniform(0.7, 1.15)), np.array([-math.sin(turn), math.cos(turn), 0]),
                 long, long * 0.5, lambda at: UP + at * 0.6, self.leaf * dice.uniform(0.8, 1.2), lambda at: 0.4 + 0.6 * min(1.0, at[2] / self.height),
                 bend=0.55 * long, steps=steps)
        return shape

    def near(self):
        return self.tree(11, 4)

    def middle(self):
        return self.tree(6, 2)


BEECH = {"leaf": (0.050, 0.112, 0.022), "bark": (0.150, 0.135, 0.115), "name": "beech"}
OAK = {"leaf": (0.068, 0.108, 0.024), "bark": (0.105, 0.085, 0.062), "name": "oak"}
# In the order of the file. `game/scenery` knows which number is what.
KINDS = [
    Spruce(1, 14.0, 2.5, 0.9),
    Spruce(2, 12.0, 2.9, 0.4),
    Pine(3, 14.0, 2.9, 15),
    Pine(4, 12.0, 3.3, 13),
    Broad(5, 13.0, 4.6, 2.2, 14, **BEECH),
    Broad(6, 11.0, 4.1, 1.7, 12, **BEECH),
    Broad(7, 10.5, 4.9, 1.9, 13, **OAK),
    Broad(8, 12.0, 5.2, 2.3, 15, **OAK),
    Bush(9, 1.5),
    Bush(10, 1.0),
    Fern(11, 0.65),
]
# So many of them have a picture for the distance.
TREES = 8
