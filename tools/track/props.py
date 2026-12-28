"""What stands beside a track that somebody made on the page: grandstands, houses, trees and all that.

A prop is a row of names and numbers. Its place is a point's index, the share of the way from the middle of that corner to
the middle of the next one, the side, and how far behind the wall it begins. So it stays beside its piece of road while the
corners are pulled about. `Land` says where that is on the map and whether there is room, and can think of props by itself.
The rows of the files follow from that.
"""
import math
import random

from circuit import SIDES
from geometry import LEFT, LayoutError

# What a slider of the page sets: its title, the least, the most, the step, what a new prop has, and the unit.
GAP = "Behind the wall"
KINDS = {
    "stand": ("Grandstand", {"long": ("Length", 15, 300, 5, 90, "m"), "deep": ("Depth", 6, 30, 1, 14, "m"), "high": ("Height", 4, 20, 1, 9, "m"), "gap": (GAP, 2, 150, 1, 3, "m")}),
    "pits": ("Pit building", {"long": ("Length", 30, 300, 5, 120, "m"), "deep": ("Depth", 8, 20, 1, 12, "m"), "high": ("Floors", 1, 3, 1, 2, ""), "gap": (GAP, 2, 100, 1, 8, "m")}),
    "forest": ("Forest", {"long": ("Length", 20, 600, 10, 120, "m"), "deep": ("Depth", 10, 120, 5, 50, "m"), "high": ("Trees for 1000 m²", 2, 30, 1, 15, ""), "gap": (GAP, 4, 100, 1, 8, "m")}),
    "town": ("Town houses", {"long": ("Length", 15, 300, 5, 80, "m"), "deep": ("Depth", 6, 20, 1, 10, "m"), "high": ("Floors", 1, 5, 1, 2, ""), "gap": (GAP, 4, 180, 1, 12, "m")}),
    "brick": ("Warehouses", {"long": ("Length", 20, 300, 5, 80, "m"), "deep": ("Depth", 8, 30, 1, 14, "m"), "high": ("Floors", 1, 6, 1, 3, ""), "gap": (GAP, 4, 180, 1, 12, "m")}),
    "hall": ("Halls", {"long": ("Length", 25, 300, 5, 90, "m"), "deep": ("Depth", 10, 40, 1, 20, "m"), "high": ("Floors", 1, 3, 1, 1, ""), "gap": (GAP, 4, 180, 1, 12, "m")}),
    "church": ("Church", {"size": ("Size", 0.5, 3, 0.1, 1.2, "×"), "turn": ("Turned", -180, 180, 5, 0, "°"), "gap": (GAP, 5, 180, 1, 20, "m")}),
    "tower": ("Brick tower", {"size": ("Size", 0.5, 3, 0.1, 1, "×"), "turn": ("Turned", -180, 180, 5, 0, "°"), "gap": (GAP, 5, 180, 1, 15, "m")}),
    "lighthouse": ("Lighthouse", {"size": ("Size", 0.5, 3, 0.1, 1, "×"), "turn": ("Turned", -180, 180, 5, 0, "°"), "gap": (GAP, 5, 180, 1, 20, "m")}),
    "crane": ("Crane", {"size": ("Size", 0.5, 3, 0.1, 1, "×"), "turn": ("Turned", -180, 180, 5, 0, "°"), "gap": (GAP, 5, 180, 1, 20, "m")}),
    "containers": ("Containers", {"size": ("Size", 0.5, 3, 0.1, 1, "×"), "turn": ("Turned", -180, 180, 5, 0, "°"), "gap": (GAP, 5, 180, 1, 10, "m")}),
    "bridge": ("Bridge", {}),
    "marshal": ("Marshal post", {}),
    "mast": ("Floodlights", {}),
    "boards": ("Ad boards", {"long": ("Length", 5, 300, 5, 50, "m"), "high": ("Above the ground", 0, 3, 0.25, 1, "m")}),
    "fence": ("Safety fence", {"long": ("Length", 5, 600, 5, 80, "m"), "high": ("Height", 1, 6, 0.5, 3, "m")}),
    "tyres": ("Tyre wall", {"long": ("Length", 5, 300, 5, 60, "m")}),
}
# How wide a house of each kind is at least and at most, and its style in the file: town.rs has them.
HOUSES = {"town": (6.8, 11.5, 1), "brick": (12.0, 17.0, 2), "hall": (22.0, 34.0, 3)}
# From the middle: how far those that stand alone reach to the back, to the front and to each side, at size 1.
SINGLE = {"church": (11.5, 3.8, 3.8), "tower": (3.8, 3.8, 3.8), "lighthouse": (5.2, 5.2, 5.2), "crane": (4.0, 4.0, 3.7), "containers": (6.1, 6.1, 3.8)}
LANDMARKS = {"lighthouse": 1, "crane": 2, "tower": 5, "containers": 6}
# Beside the wall: how far it begins and ends behind it, and half of its length.
SMALL = {"marshal": (1.2, 3.6, 2.4), "mast": (2.7, 3.3, 0.4), "bridge": (1.0, 3.6, 1.5)}
# One floor of the pit building is as high as that in m.
FLOOR = 3.7
# The game has no more rows than that in a section of the file for looks, and no more trees.
MOST_ROWS, MOST_TREES, MOST_PROPS = 200, 7000, 600
# The road is looked at in steps of this many m, and what stands there in cells as large as that.
STEP, CELL, NEAR = 5.0, 3.0, 50.0
# A strip of forest is at least that deep. It is longer the more its distance to the road may differ from the wall's.
LEAST_WOOD, STRIP, LOOSE = 6.0, 10.0, 6.0
# Forests grow together if no more than that is between them along the road, and nobody has built there.
JOIN = 80.0


def props_of(asked, count):
    """The rows that the page sent, or None if the tool is to think of them."""
    if asked is None:
        return None
    if len(asked) > MOST_PROPS:
        raise LayoutError(f"there may be {MOST_PROPS} props at most")
    result = []
    for prop in asked:
        _, sliders = KINDS[prop["kind"]]
        row = {"kind": prop["kind"], "corner": range(count)[prop["corner"]], "share": min(1.0, max(0.0, float(prop["share"]))), "side": SIDES[SIDES.index(prop["side"])]}
        for key, (title, least, most, _, _, _) in sliders.items():
            row[key] = min(most, max(least, float(prop[key])))
            if title == "Floors":
                # The game takes no halves, and would leave out everything.
                row[key] = round(row[key])
        result.append(row)
    return result


class Land:
    """The land beside a circuit, and what may stand there."""

    def __init__(self, circuit, middles):
        """`middles` are those of the corners, in the order of the points."""
        self.circuit, self.middles, self.length = circuit, middles, circuit.length
        self.count = len(circuit.stations)
        self.walls = {side: [circuit.wall_at(s, side) for s in circuit.stations] for side in SIDES}
        self.near = {}
        for i, s in enumerate(circuit.stations):
            x, y, angle, _ = circuit.line.at(s)
            self.near.setdefault((x // NEAR, y // NEAR), []).append((x, y, -math.sin(angle), math.cos(angle), i))
        self.kept = {}

    def where(self, prop):
        """The distance from the start line."""
        here, after = self.middles[prop["corner"]], self.middles[(prop["corner"] + 1) % len(self.middles)]
        return (here + prop["share"] * ((after - here) % self.length)) % self.length

    def anchor(self, s):
        """The other way round."""
        past = [(s - middle) % self.length for middle in self.middles]
        i = past.index(min(past))
        way = (self.middles[(i + 1) % len(self.middles)] - self.middles[i]) % self.length
        return {"corner": i, "share": round(past[i] / way, 5)}

    def new(self, kind, s, side, **more):
        prop = {"kind": kind, **self.anchor(s), "side": side}
        for key, (_, least, most, step, usual, _) in KINDS[kind][1].items():
            prop[key] = min(most, max(least, step * round(more.get(key, usual) / step)))
        return prop

    def station(self, s):
        return round(s / self.length * self.count) % self.count

    def wall(self, s, side):
        return self.walls[side][self.station(s)]

    def furthest(self, start, long, side):
        """Of the wall there."""
        first, last = math.floor(start / self.length * self.count), math.ceil((start + long) / self.length * self.count)
        return max(self.walls[side][i % self.count] for i in range(first, last + 1))

    def is_free(self, x, y, more):
        """Whether a place is not between the walls, and so far behind them. A wall is nearer to its own road than to any
        other one, so the nearest road says it."""
        column, row, best = x // NEAR, y // NEAR, (4 * NEAR * NEAR,)
        for i in (-1, 0, 1):
            for k in (-1, 0, 1):
                for px, py, left_x, left_y, station in self.near.get((column + i, row + k), ()):
                    square = (x - px) ** 2 + (y - py) ** 2
                    if square < best[0]:
                        best = square, station, (x - px) * left_x + (y - py) * left_y
        if len(best) == 1:
            return True
        square, station, across = best
        return math.sqrt(square) >= self.walls[LEFT if across > 0 else -LEFT][station] + more

    def row(self, start, long, side, front, back):
        """The outline of something along the road: its front from one end to the other, and its back the other way."""
        steps = max(1, math.ceil(long / STEP))
        places = [start + long * i / steps for i in range(steps + 1)]
        return [self.circuit.line.beside(s, side * front) for s in places] + [self.circuit.line.beside(s, side * back) for s in reversed(places)]

    def seen(self, prop):
        """Where a prop is, by itself: `at` for its middle, `parts` for outlines of four or more corners, `line` along the
        wall, `rows` for the file, `trees`, and `why` it can't be there."""
        key = tuple(prop.values())
        if key not in self.kept:
            if len(self.kept) > 3000:
                self.kept.clear()
            self.kept[key] = self._seen(prop)
        return self.kept[key]

    def _seen(self, prop):
        kind, side, middle = prop["kind"], prop["side"], self.where(prop)
        beside, wall, long = self.circuit.line.beside, self.wall(middle, side), prop.get("long", 0.0)
        start = middle - 0.5 * long
        if kind == "forest":
            return self._forest(prop, start, middle, wall)
        if kind in ("stand", "pits"):
            front = max(wall + prop["gap"], self.furthest(start, long, side) + 2.0)
            back = front + prop["deep"]
            outline = self.row(start, long, side, front, back)
            steps, why = math.ceil(prop["deep"] / 3), None
            half = len(outline) // 2
            places = [blend(outline[i], outline[-1 - i], k / steps) for i in range(half) for k in range(steps + 1)]
            bends = max(side * self.circuit.line.at(start + i * STEP)[3] for i in range(int(long / STEP) + 2))
            if bends * back > 0.9:
                why = "it is too long or too far away for the inside of this corner"
            elif not all(self.is_free(x, y, 1.6) for x, y in places):
                why = "it would stand on another piece of the road"
            return {"at": beside(middle, side * (front + 0.5 * prop["deep"])), "parts": [outline], "places": [places], "rows": [(start, start + long, side, front, prop["deep"])], "why": why}
        if kind in HOUSES:
            return self._houses(prop, start, middle, wall)
        if kind in SINGLE:
            back, ahead, aside = (prop["size"] * reach for reach in SINGLE[kind])
            offset = wall + prop["gap"] + max(back, ahead, aside)
            x, y = beside(middle, side * offset)
            # At 0 degrees it looks at the road.
            angle = self.circuit.line.at(middle)[2] - side * 0.5 * math.pi + math.radians(prop["turn"])
            cosine, sine = math.cos(angle), math.sin(angle)
            outline = [(x + p * cosine - q * sine, y + p * sine + q * cosine) for p, q in ((ahead, aside), (-back, aside), (-back, -aside), (ahead, -aside))]
            places = filled(outline)
            why = None if all(self.is_free(px, py, 2.5) for px, py in places) else "it would stand on the road"
            degrees = math.degrees(math.remainder(angle, 2 * math.pi))
            return {"at": (x, y), "parts": [outline], "places": [places], "rows": [(middle, side, offset, degrees, x, y)], "why": why}
        if kind in SMALL:
            near, far, half = SMALL[kind]
            parts = [self.row(middle - half, 2 * half, its, self.wall(middle, its) + near, self.wall(middle, its) + far) for its in (SIDES if kind == "bridge" else (side,))]
            at = beside(middle, 0.0) if kind == "bridge" else beside(middle, side * (wall + 0.5 * (near + far)))
            return {"at": at, "parts": parts, "places": [filled(part[:1] + part[len(part) // 2 - 1:len(part) // 2 + 1] + part[-1:]) for part in parts], "rows": [(middle, side)], "why": None}
        # Along the wall.
        steps = max(1, math.ceil(long / STEP))
        line = [beside(s, side * self.wall(s, side)) for s in (start + long * i / steps for i in range(steps + 1))]
        return {"at": beside(middle, side * wall), "parts": [], "places": [], "line": line, "rows": [(start, start + long, side)], "why": None}

    def _houses(self, prop, start, middle, wall):
        """About the houses that the game builds there. It throws its own dice for how wide each of them is."""
        side, line, (narrow, wide, _) = prop["side"], self.circuit.line, HOUSES[prop["kind"]]
        dice, past, parts, spans = random.Random(f"{prop['kind']} {prop['corner']}"), 0.0, [], []
        while True:
            s = start + past
            width, front = dice.uniform(narrow, wide), self.wall(s, side) + prop["gap"]
            reach = width / max(0.25, 1 - side * front * line.at(s)[3])
            past += reach
            if past > prop["long"] + 0.3 * reach:
                break
            front = max(front, self.wall(s + reach, side) + prop["gap"])
            (ax, ay), (bx, by) = line.beside(s, side * front), line.beside(s + reach, side * front)
            ahead = math.dist((ax, ay), (bx, by)) or 1.0
            out = side * prop["deep"] / ahead
            away = -(by - ay) * out, (bx - ax) * out
            outline = [(ax, ay), (bx, by), (bx + away[0], by + away[1]), (ax + away[0], ay + away[1])]
            if all(self.is_free(x, y, 3.0) for x, y in filled(outline)):
                parts.append(outline)
                spans.append((s, s + reach))
        at = line.beside(middle, side * (wall + prop["gap"] + 0.5 * prop["deep"]))
        return {"at": at, "parts": parts, "places": [filled(part) for part in parts], "spans": spans, "rows": [], "why": None if parts else "there is no room for a house"}

    def _forest(self, prop, start, middle, wall):
        wood = self._wood(prop, prop, start, prop["long"])
        at = self.circuit.line.beside(middle, prop["side"] * (wall + prop["gap"] + 0.5 * prop["deep"]))
        return {"at": at, "places": [], **wood, "why": None if wood["rows"] else "there is no room for trees"}

    def _wood(self, prop, after, start, long):
        """Strips along the wall, that go over from what the sliders of one forest say to those of another. None goes further
        than to where another piece of road is as near."""
        side, rooms, line, count = prop["side"], self.circuit.rooms(), self.circuit.line, max(1, round(long / STRIP))
        strips, step = [], long / count
        for i in range(count):
            s = start + i * step
            gap, deep, high = (prop[key] + (after[key] - prop[key]) * (i + 0.5) / count for key in ("gap", "deep", "high"))
            stations = [self.station(s + share * step) for share in (0, 0.5, 1)]
            front = max(self.walls[side][it] for it in stations) + gap
            back = min(front + deep, 0.97 * min(rooms[it][side] for it in stations))
            if back - front >= LEAST_WOOD:
                # The game counts trees by the road's length, which isn't the forest's in a bend.
                bend = max(0.1, 1 - side * line.at(s + 0.5 * step)[3] * 0.5 * (front + back))
                strips.append((s, s + step, side, front, back, 0.001 * high * bend))
        # Its outline, or several if there is no room somewhere in between.
        groups = []
        for strip in strips:
            if groups and abs(groups[-1][-1][1] - strip[0]) < 0.01:
                groups[-1].append(strip)
            else:
                groups.append([strip])
        parts = [[line.beside(s, side * front) for start, end, _, front, _, _ in group for s in (start, end)]
                 + [line.beside(s, side * back) for start, end, _, _, back, _ in reversed(group) for s in (end, start)] for group in groups]
        dice, trees = random.Random(f"{prop['corner']} {side} {round(start)}"), []
        for start, end, _, front, back, density in strips:
            for _ in range(int(density * (end - start) * (back - front) + dice.random())):
                trees.append(line.beside(dice.uniform(start, end), side * dice.uniform(front, back)))
        return {"parts": parts, "rows": strips, "trees": trees}

    def _between(self, props, seen):
        """The trees between each forest and the next one, if they are near enough to grow together."""
        spans = {side: [] for side in SIDES}
        for prop, it in zip(props, seen):
            kind = prop["kind"]
            if not it["why"] and (kind in ("forest", "stand", "pits") or kind in HOUSES or kind in SINGLE):
                long, deep = (prop["long"], prop["deep"]) if "long" in prop else [2 * SINGLE[kind][0] * prop["size"]] * 2
                spans[prop["side"]].append(((self.where(prop) - 0.5 * long) % self.length, long, prop["gap"], prop["gap"] + deep, prop, it))
        for some in spans.values():
            for start, long, front, back, prop, it in some:
                if prop["kind"] != "forest":
                    continue
                end = (start + long) % self.length
                # A grandstand in front of the trees isn't between them.
                others = [other for other in some if other[4] is not prop and other[2] < back and other[3] > front]
                gap, after = min((((other[0] - end) % self.length, other[4]) for other in others), key=lambda one: one[0], default=(0, prop))
                is_inside = any((end - other[0]) % self.length < other[1] for other in others)
                if after["kind"] == "forest" and not is_inside and 0.01 < gap < JOIN:
                    key = (*prop.values(), *after.values())
                    if key not in self.kept:
                        self.kept[key] = self._wood(prop, after, end, gap)
                    for name, more in self.kept[key].items():
                        it[name] = it[name] + more

    def placed(self, props):
        """What `seen` says of each of them, with those left out that are in the way of others. The later ones give way,
        houses to all that stands alone, and what is small to what is large. Trees grow around everything, and forests
        together."""
        result, taken = [dict(self.seen(prop)) for prop in props], {}
        turns = [lambda kind: kind in ("stand", "pits") or kind in SINGLE, lambda kind: kind in HOUSES, lambda kind: kind in SMALL]
        for is_now in turns:
            beside = around(taken)
            for prop, it in zip(props, result):
                if not is_now(prop["kind"]) or it["why"]:
                    continue
                cells = [cells_of(places) for places in it["places"]]
                # The game doesn't build each house exactly here, so there is a little more room around them.
                before = beside if prop["kind"] in HOUSES else taken
                others = [next((before[cell] for cell in some if cell in before), None) for some in cells]
                if prop["kind"] in HOUSES and not all(others):
                    # Only the houses that are in the way.
                    it["parts"] = [part for part, other in zip(it["parts"], others) if not other]
                    it["spans"] = [span for span, other in zip(it["spans"], others) if not other]
                    cells = [some for some, other in zip(cells, others) if not other]
                elif any(others):
                    it["why"] = f"it is in the way of: {next(filter(None, others))}"
                    continue
                for cell in set().union(*cells):
                    taken[cell] = KINDS[prop["kind"]][0].lower()
        self._between(props, result)
        beside, count = around(taken), 0
        for it in result:
            if "trees" in it:
                it["trees"] = [(x, y) for x, y in it["trees"] if (int(x // CELL), int(y // CELL)) not in beside]
                count += len(it["trees"])
        if count > MOST_TREES:
            # The game thins them out everywhere too.
            for it in result:
                if "trees" in it:
                    it["trees"] = [tree for i, tree in enumerate(it["trees"]) if int(i * MOST_TREES / count) < int((i + 1) * MOST_TREES / count)]
        return result

    def moved(self, prop, x, y):
        """The same prop with its middle at another place of the map, or as near to that as it may be."""
        line, best = self.circuit.line, None
        for i, s in enumerate(self.circuit.stations):
            px, py, angle, _ = line.at(s)
            square = (x - px) ** 2 + (y - py) ** 2
            if best is None or square < best[0]:
                best = square, s, (x - px) * math.cos(angle) + (y - py) * math.sin(angle), (y - py) * math.cos(angle) - (x - px) * math.sin(angle)
        _, s, ahead, across = best
        bend = 1 - line.at(s)[3] * across
        s = (s + ahead / max(0.3, bend)) % self.length
        kind, side = prop["kind"], prop["side"] if prop["kind"] == "bridge" else LEFT if across > 0 else -LEFT
        prop = {**prop, **self.anchor(s), "side": side}
        if "gap" in prop:
            half = prop["size"] * max(SINGLE[kind]) if kind in SINGLE else 0.5 * prop["deep"]
            _, least, most, _, _, _ = KINDS[kind][1]["gap"]
            prop["gap"] = min(most, max(least, round(2 * (abs(across) - self.wall(s, side) - half)) / 2))
        return prop

    def proposal(self, seed=0):
        """Props that suit the track: more people where there is more to see, and trees in between."""
        return Proposal(self, seed).props


def blend(a, b, t):
    return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t


def cells_of(places):
    return {(int(x // CELL), int(y // CELL)) for x, y in places}


def around(taken):
    """These cells and all next to them."""
    return {(i + p, k + q): what for (i, k), what in taken.items() for p in (-1, 0, 1) for q in (-1, 0, 1)}


def filled(outline):
    """Places all over a shape with four corners, no more than a cell apart."""
    a, b, c, d = outline
    along, across = math.ceil(math.dist(a, b) / CELL) + 1, math.ceil(math.dist(b, c) / CELL) + 1
    return [blend(blend(a, b, i / along), blend(d, c, i / along), k / across) for i in range(along + 1) for k in range(across + 1)]


class Proposal:
    def __init__(self, land, seed):
        self.land, self.props, self.length, self.taken = land, [], land.length, set()
        self.dice = random.Random(f"proposal {seed}")
        self.corners = land.circuit.corners
        # The straight after each corner: from, to. The last one goes over the start line, to beyond the lap's length.
        self.straights = [(corner.end, corner.end + (after.start - corner.end) % self.length) for corner, after in zip(self.corners, self.corners[1:] + self.corners[:1])]
        # The pits are inside of the lap.
        self.home = LEFT if sum(corner.side * abs(self.turned(corner)) for corner in self.corners) > 0 else -LEFT
        self._start()
        self._corners()
        self._places()
        self._small()
        self._woods()

    def turned(self, corner):
        return (corner.arc_end - corner.arc_start) / corner.radius

    def add(self, kind, s, side, **more):
        """Only if there is room for it, and it doesn't get in the way of the others."""
        prop = self.land.new(kind, s, side, **more)
        seen = self.land.seen(prop)
        cells = [cells_of(places) for places in seen["places"]]
        blocked = sum(not cell.isdisjoint(self.taken) for cell in cells)
        if seen["why"] or blocked > (0.4 * len(cells) if kind in HOUSES else 0):
            return False
        self.taken.update(*cells)
        self.props.append(prop)
        return True

    def add_longest(self, kind, start, end, side, least, most, **more):
        """As long as there is room, in the middle of a stretch."""
        long = min(most, end - start)
        while long >= least:
            if self.add(kind, 0.5 * (start + end), side, long=long, **more):
                return long
            long *= 0.75
        return 0

    def beside(self, start, end, side):
        """The part of a straight where the wall is near, since it goes away from the road towards some corners. If that is
        too short, all of it."""
        steps = [start + i * STEP for i in range(int((end - start) / STEP) + 1)]
        least = min((self.land.wall(s, side) for s in steps), default=0)
        near = [s for s in steps if self.land.wall(s, side) < least + 4]
        return (near[0], near[-1]) if near and near[-1] - near[0] > 45 else (start, end)

    def _start(self):
        """The pit building and the main grandstand, across from each other."""
        start, end = self.straights[-1]
        for kind, side, most, more in (("pits", self.home, 180, {}), ("stand", -self.home, 200, {"deep": 16, "high": 11})):
            a, b = self.beside(start, end, side)
            # Around the line, if there is as much road on both of its sides.
            half = min(0.5 * most, max(0.25 * (b - a), min(self.length - a, b - self.length)))
            middle = min(max(self.length, a + half), b - half)
            long = self.add_longest(kind, middle - half, middle + half, side, 30, most, **more)
            if long:
                self.add("fence", middle, side, long=long + 20, high=3 if side != self.home else 1.5)
                for end_ in (-1, 1):
                    self.add("mast", middle + end_ * (0.5 * long + 12), side)
                if side == self.home and self.dice.random() < 0.8:
                    self.add_longest("hall", middle - half, middle + half, side, 60, 150, gap=8 + 12 + 22)

    def _corners(self):
        """Grandstands where cars brake most, on the outside. There are tyres before the wall."""
        def braking(i):
            start, end = self.straights[i - 1]
            return (end - start) / (self.corners[i].radius + 40) * (1 if self.corners[i].radius < 160 else 0.2) * self.dice.uniform(0.75, 1.25)

        wanted = max(2, round(self.length / 800))
        for i in sorted(range(len(self.corners)), key=braking, reverse=True):
            corner = self.corners[i]
            if wanted and min(corner.start, self.length - corner.end) > 60:
                long = self.add_longest("stand", corner.arc_start - 25, max(corner.arc_end + 25, corner.arc_start + 45), -corner.side, 35, 140, deep=self.dice.choice((12, 14, 16)), high=self.dice.choice((7, 8, 9, 10)))
                if long:
                    wanted -= 1
                    self.add("fence", 0.5 * (corner.arc_start + corner.arc_end), -corner.side, long=long + 20, high=3)
            start, end = self.straights[i - 1]
            if end - start > 70 and corner.radius < 200:
                self.add("tyres", corner.middle, -corner.side, long=min(150, corner.end - corner.start + 20))

    def _places(self):
        """A village with a church, and perhaps a place where people work, each beside a straight of its own."""
        free = sorted(self.straights[:-1], key=lambda it: (it[1] - it[0]) * self.dice.uniform(0.7, 1.3), reverse=True)
        kinds = [("town", "church", 2), ("brick", self.dice.choice(("tower", "crane", "containers")), 3)][:2 if self.length > 2200 else 1]
        for (kind, mark, floors), (start, end) in zip(kinds, free):
            for side in (-self.home, self.home):
                a, b = self.beside(start, end, side)
                long = self.add_longest(kind, a, b, side, 30, 170, gap=14, high=floors)
                if not long:
                    continue
                middle = 0.5 * (a + b)
                self.add_longest(kind, middle - 0.35 * long, middle + 0.35 * long, side, 30, 120, gap=46, high=max(1, floors - 1))
                for way in (0.5 * long + 22, -0.5 * long - 22):
                    if self.add(mark, middle + way, side, gap=18, turn=self.dice.choice((-20, 0, 15, 30))):
                        break
                break
        for start, end in free[len(kinds):len(kinds) + max(1, round(self.length / 3000))]:
            if end - start > 60:
                self.add("bridge", start + self.dice.uniform(0.35, 0.6) * (end - start), self.home)

    def _small(self):
        """Marshals before the corners, and boards where cars come towards them."""
        last = -1000.0
        for i, corner in enumerate(self.corners):
            start, end = self.straights[i - 1]
            at = corner.start - 12
            if at - last > 110 and (self.add("marshal", at, corner.side) or self.add("marshal", at, -corner.side)):
                last = at
            if end - start > 110:
                self.add("boards", corner.start - 55, corner.side, long=min(80, 0.4 * (end - start)), high=1)

    def _woods(self):
        """Trees where nothing else is, and behind the grandstands."""
        taken, behind = {side: [] for side in SIDES}, []
        for prop in self.props:
            if "gap" not in prop:
                continue
            where, half = self.land.where(prop), 0.5 * prop.get("long", 24.0 * prop.get("size", 1))
            taken[prop["side"]].append((where, half + 12))
            if prop["kind"] == "stand":
                behind.append((where, 2 * half + 20, prop["side"], prop["gap"] + prop["deep"] + 10))
        for where, long, side, gap in behind:
            self.add("forest", where, side, long=long, deep=self.dice.choice((30, 40, 50)), gap=gap, high=16)
        for side in SIDES:
            s = self.dice.uniform(0, 40)
            while s < self.length - 30:
                long = min(self.dice.uniform(70, 230), self.length - s)
                # It ends where the next thing begins, and goes on behind it.
                for where, half in taken[side]:
                    inside = (s - where + half) % self.length
                    if inside < 2 * half:
                        s, long = s + 2 * half - inside + 1, 0
                        break
                    long = min(long, self.length - inside)
                if long >= 25:
                    self.add("forest", s + 0.5 * long, side, long=long, deep=self.dice.uniform(30, 80), gap=self.dice.uniform(5, 14), high=self.dice.uniform(9, 20))
                    # One goes over into the next, because they grow together.
                    s += long + 30
                else:
                    s += max(5, long)


def strips_of(rows, loose):
    """Fewer rows of forest: neighbours become one where all their distances to the road differ by less than `loose` m, and
    what grows there isn't much thicker or thinner."""
    result, some = [], []
    for row in [*rows, None]:
        if some:
            fronts, backs, thick = ([it[i] for it in (*some, row or some[0])] for i in (3, 4, 5))
            if not row or abs(some[-1][1] - row[0]) > 0.01 or some[0][2] != row[2] or max(fronts) - min(fronts) > loose or max(backs) - min(backs) > 2 * loose or max(thick) > (1.2 + 0.03 * loose) * min(thick) or min(backs) - max(fronts) < LEAST_WOOD:
                start, end = some[0][0], some[-1][1]
                density = sum((it[1] - it[0]) * it[5] for it in some) / (end - start)
                result.append((start, end, some[0][2], max(it[3] for it in some), min(it[4] for it in some), density))
                some = []
        some.append(row)
    return result


def planted(long, deep, density):
    """How many trees the game plants. It has one in each cell of a grid, and rounds down how many of them there are along
    and across the forest."""
    cell = density ** -0.5
    return max(1, int(long / cell)) * max(1, int(deep / cell))


def density_for(long, deep, density):
    """The one in the file, in thousandths, with which the game plants as many trees as this one says."""
    wanted = density * long * deep
    return min((it / 1000 for it in range(1, 100)), key=lambda it: (abs(planted(long, deep, it) - wanted), abs(it - density)))


class Placed:
    """Those props for which there is room, as rows of the files."""

    def __init__(self, land, props):
        self.length, self.stands, self.sections = land.length, [], {}
        found = [(prop, it) for prop, it in zip(props, land.placed(props)) if not it["why"]]
        self.left_out = len(props) - len(found)
        woods = []
        for prop, it in found:
            kind, row = prop["kind"], next(iter(it["rows"]), None)
            if kind == "forest":
                woods += it["rows"]
                continue
            if kind in ("stand", "pits"):
                start, end, side, front, deep = row
                self.stands.append((start % self.length, end % self.length, side, front, deep, prop["high"] * (FLOOR if kind == "pits" else 1)))
                if kind == "pits":
                    self._add("pits", "from, to, side, floors", start, end, side, prop["high"])
            elif kind in HOUSES:
                # A row for each group of houses, as the game knows nothing of the gaps between them.
                groups = []
                for start, end in it["spans"]:
                    if groups and abs(start - groups[-1][1]) < 0.01:
                        groups[-1][1] = end
                    else:
                        groups.append([start, end])
                for start, end in groups:
                    self._add("houses", "from, to, side, offset, depth, floors, style", start, end, prop["side"], prop["gap"], prop["deep"], prop["high"], HOUSES[kind][2])
            elif kind == "church":
                self._add("chapels", "at, side, offset, turn, size", *row[:4], prop["size"])
            elif kind in LANDMARKS:
                _, _, _, turn, x, y = row
                self._add("landmarks", "x, y, turn, size, kind", x, y, turn, prop["size"], LANDMARKS[kind], is_place=True)
            elif kind == "bridge":
                self._add("bridges", "at", row[0])
            elif kind in ("marshal", "mast"):
                self._add(f"{kind}s", "at, side", *row)
            elif kind == "tyres":
                self._add("barriers", "from, to, side, kind", *row, 2)
            else:
                self._add({"boards": "boards", "fence": "fences"}[kind], {"boards": "from, to, side, up", "fence": "from, to, side, height"}[kind], *row, prop["high"])
        loose = LOOSE
        rows = strips_of(woods, loose)
        while len(rows) > MOST_ROWS and loose < 1000:
            loose *= 1.3
            rows = strips_of(woods, loose)
        # The game thins them out by itself if there are too many, but then it rounds down much more.
        thin, count = 1.0, MOST_TREES + 1
        while count > MOST_TREES:
            trees = [(start, end, side, front, back - front, density_for(end - start, back - front, thin * density)) for start, end, side, front, back, density in rows]
            thin, count = 0.95 * thin, sum((end - start) * deep * density for start, end, _, _, deep, density in trees)
        for row in trees:
            self._add("trees", "from, to, side, offset, depth, density", *row)
        for name, (_, rows) in self.sections.items():
            if len(rows) > MOST_ROWS:
                raise LayoutError(f"there are too many {name}: {MOST_ROWS} are allowed")
        for name, laps in (("boards", 3), ("houses", 6)):
            if sum((row[1] - row[0]) % self.length for row in self.sections.get(name, ("", []))[1]) > 0.99 * laps * self.length:
                raise LayoutError(f"the {name} are too long: all together may go {laps} times round the lap")

    def _add(self, name, columns, *row, is_place=False):
        row = list(row)
        # Distances are inside of the lap, whose length the game may take for a little less.
        for i in range(0 if is_place else 2 if columns.startswith("from") else 1):
            row[i] = min(row[i] % self.length, self.length - 0.2)
        self.sections.setdefault(name, (columns, []))[1].append(row)

    def scene_text(self, name):
        out = ["# What stands beside the track, made by tools/track/maker.py. Nobody drives by this: it is only how things look.", "# The comments of content/tracks/falkenbruch.scene explain the sections.", "", "[signs]", f"name = {name}"]
        for section, (columns, rows) in self.sections.items():
            out += ["", f"[{section}]", f"columns = {columns}"]
            out += [", ".join(f"{value:.3f}".rstrip("0").rstrip(".") for value in row) for row in rows]
        return "\n".join(out) + "\n"
