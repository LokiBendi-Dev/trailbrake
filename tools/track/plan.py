"""A layout made of points on a map, where the straights would meet if there were no corners between them.

Whoever places the points only says how wide each corner is to be. All else follows from that: easing curves, banking,
kerbs, walls, sectors and the start line. The road is level unless it gets heights, and there is grass up to the walls.
"""
import math

from circuit import CROSSFALL, SIDES, TURNOVER, profile_rows, rooms_along
from geometry import FREE, LEFT, RIGHT, Blend, Corner, Heights, LayoutError, Straight
from parts import FAST, MEDIUM, SLOW, Targets

LEAST_RADIUS = 20.0
# A corner turns by at least 4 degrees and at most 150. Further round, its two straights would meet too far away.
LEAST_ANGLE, MOST_ANGLE = 4.0, 150.0
# An easing curve is this many times the square root of the radius long, as in the tracks that were made by hand: a car
# takes about as much time for each. Beyond the most, it is long enough for any speed.
EASE, MOST_EASE = 4.8, 60.0
# The share of a corner that its easing curves may take. So a slight bend is a wide one.
EASED = 0.7
# Between two corners.
LEAST_STRAIGHT = 5.0
# Kerbs of corners with less than this between them run into each other, which they can only do if they are alike.
KERBS_APART = 60.0
# The start line needs room for the kerbs of the corners before and after it.
START_STRAIGHT = 80.0
# The walls' offsets: beside a straight, and on the outside of a corner. They come closer by this much for each metre.
NEAR_WALL, FAR_WALL, WALL_SLOPE = 14.0, 40.0, 0.3
# How much of the way to another stretch a wall may use. It is less than `sim/track` takes, for grass between two walls.
ROOM_USED = 0.8
# About how far apart the heights are that make the road's curve up and down.
RISE_STEP = 20.0
# The game's reader refuses 20%. The sharpest crests and dips are those that the computer's drivers still got over.
STEEPEST, SHARPEST = 0.17, 40
# How far a corner may lean out of its turn and into it, in degrees. The game's reader refuses a road whose edge rises by
# more than 15% against its middle.
LEAST_CAMBER, MOST_CAMBER, EDGE_SLOPE = -5.0, 15.0, 0.15
# The road's edge may fall away with this acceleration in m/s^2 below the quickest car, or else its wheels get light. For
# that, its speed is estimated: squared, this much for each metre of a corner's radius and this much more, since its line is
# wider than the corner, then this much for each metre before or after the corner, and this at most.
MOST_FALL = 4.0
WIDER, LEAST_SQUARE, BRAKED, MOST_SQUARE = 40.0, 240.0, 20.0, 5600.0
# Where there is no room for a camber, it gets smaller by this much at a time, in degrees.
CAMBER_STEP = 0.5
# Which edge of the road makes a corner's camber, while the other one stays as high as it was: the one inside the turn, the
# one outside, or each of them half.
INSIDE, BOTH, OUTSIDE = -1, 0, 1
# How strong the asphalt's bumps are all around: 0 is as smooth as glass, and 1 a very good public road.
BUMPS = 0.3
# About how far apart the road's heights are where a camber lifts or lowers its middle.
LIFT_STEP = 10.0


def least_radius(angle):
    """Of a corner that turns by this many degrees."""
    share = EASED * math.radians(abs(angle))
    return max(LEAST_RADIUS, min((EASE / share) ** 2, MOST_EASE / share))


def easing(radius):
    """How long the curves are that lead into a corner and out of it."""
    return min(EASE * math.sqrt(radius), MOST_EASE)


def gentle(heights, length):
    """More heights along the closed lap, from rows of distance and height. Between two of the rows, the road stays between
    their heights. A cubic spline through a few of them alone would make hills that nobody wanted."""
    count = len(heights)
    ways = [(heights[(i + 1) % count][0] - heights[i][0]) % length for i in range(count)]
    slopes = [(heights[(i + 1) % count][1] - heights[i][1]) / ways[i] for i in range(count)]
    # At a top or a bottom the road is level. Elsewhere this mean of the slopes before and after is never too steep.
    slants = []
    for i in range(count):
        before, after, one, two = slopes[i - 1], slopes[i], ways[i - 1], ways[i]
        slants.append(3 * (one + two) / ((one + 2 * two) / before + (2 * one + two) / after) if before * after > 0 else 0.0)
    result = []
    for i, (s, height) in enumerate(heights):
        rise, steps = slopes[i] * ways[i], max(1, round(ways[i] / RISE_STEP))
        for t in (k / steps for k in range(steps)):
            curve = rise * t * t * (3 - 2 * t) + ways[i] * t * (1 - t) * ((1 - t) * slants[i] - t * slants[(i + 1) % count])
            result.append((s + t * ways[i], height + curve))
    return result


class Plan:
    """It has what the modules in layouts/ have, so `Circuit` takes it as one of them.

    `points` are rows of x, y and the wanted radius, in the order in which one drives. A corner gets a smaller radius if
    there is no room for the wanted one. A fourth number is its camber in degrees, which follows from the radius if it is
    missing or None. A fifth one is INSIDE, BOTH or OUTSIDE.
    `hills` are rows of a point's index, a share of the way from the middle of its corner to that of the next one, and the
    road's height there. So a hill stays where it is while others are moved.
    """

    HEADER = "Made by tools/track/maker.py. Units are m, s, kg and rad, x is east, y is north, and offsets are positive to the left."
    SECTORS = "The second and the third sector begin on straights, about a third of the lap apart."
    NOSES = []
    # The game's own tracks have 1 to 3.
    PATTERN = 4

    def __init__(self, name, width, points, hills=()):
        self.NAME, self.CORNER_COUNT = name, len(points)
        self.width, self.hills = width, hills
        if len(points) < 3:
            raise LayoutError("a lap needs at least 3 corners")
        sides = [(b[0] - a[0], b[1] - a[1]) for a, b in zip(points, points[1:] + points[:1])]
        self.lengths = [math.hypot(*side) for side in sides]
        for i, length in enumerate(self.lengths):
            if length < 1:
                raise LayoutError(f"corners {i + 1} and {(i + 1) % len(points) + 1} are at the same place")
        headings = [math.degrees(math.atan2(y, x)) for x, y in sides]
        self.angles = [(after - before + 180) % 360 - 180 for before, after in zip(headings[-1:] + headings, headings)]
        turns = round(sum(self.angles) / 360)
        if turns not in SIDES:
            raise LayoutError("the lap crosses itself")
        for i, angle in enumerate(self.angles):
            if abs(angle) < LEAST_ANGLE:
                raise LayoutError(f"corner {i + 1} hardly turns: pull it out, or remove it")
            if abs(angle) > MOST_ANGLE:
                raise LayoutError(f"corner {i + 1} turns too far for one corner: put another one beside it")
        # Empty for a corner without one of its own.
        self.cambers = [[camber for camber in point[3:4] if camber is not None] for point in points]
        self.places = [point[4] if len(point) > 4 else BOTH for point in points]
        if not all(place in (INSIDE, BOTH, OUTSIDE) for place in self.places):
            raise LayoutError("a camber is made inside the turn, outside it or on both sides")
        for i, camber in enumerate(self.cambers):
            if camber and not LEAST_CAMBER <= camber[0] <= MOST_CAMBER:
                raise LayoutError(f"the camber of corner {i + 1} has to be from {LEAST_CAMBER:.0f} to {MOST_CAMBER:.0f} degrees")
        corners, straights = self._fit([point[2] for point in points])
        self._lean(corners, straights)

        for _ in corners:
            for i, straight in enumerate(straights):
                pair = corners[i], corners[(i + 1) % len(corners)]
                if straight < KERBS_APART:
                    pair[0].features["kerb"] = pair[1].features["kerb"] = min(corner.features["kerb"] for corner in pair)

        # The start line is on the longest straight. The cars of a race stand before it, so there is more of it than after.
        last = max(range(len(points)), key=lambda i: straights[i])
        if straights[last] < START_STRAIGHT:
            raise LayoutError(f"the start line needs a straight of {START_STRAIGHT:.0f} m, and the longest one is {straights[last]:.0f} m")
        after = max(30.0, 0.35 * straights[last])
        before = straights[last] - after
        self.START = -min(250.0, before - 5)
        self.HEADING = headings[last]
        way = (corners[last].reach() + before) / self.lengths[last]
        # Where the line is on the map, which is the origin of the track's file.
        self.origin = (points[last][0] + way * sides[last][0], points[last][1] + way * sides[last][1])

        bends = [(last + 1 + i) % len(points) for i in range(len(points))]
        # Which of the points becomes corner 1.
        self.first = bends[0]
        self.ELEMENTS = [Straight(after)]
        for i, k in enumerate(bends):
            corners[k].number, corners[k].name = i + 1, f"Corner {i + 1}"
            self.ELEMENTS += [corners[k], Straight(straights[k])]
        self.ELEMENTS[-1].length = before
        # The lap closes already but for the last digits, which the two straights take that are the least parallel.
        one = max(range(len(points)), key=lambda i: abs(math.sin(math.radians(headings[bends[i]] - self.HEADING))))
        self.ELEMENTS[0].length = self.ELEMENTS[2 * one + 2].length = FREE

        # The first car of a race stands on the outside of the first corner.
        self.POLE = RIGHT if corners[self.first].side == LEFT else LEFT
        self.TARGETS = Targets(turns=turns, length=(500, 12000), corners=(3, 60), width=(8, 16), longest_stretch=(0, math.inf),
                               hairpin_speed=(0, math.inf), height_range=(0, 150), slope=STEEPEST,
                               banked={corner.name: (LEAST_CAMBER, MOST_CAMBER) for corner in corners}, edge_slope=EDGE_SLOPE, outward=math.inf,
                               lightness=math.inf, crest=SHARPEST, dip=SHARPEST, ground_slope=None)

    def _corner(self, i, radius):
        angle = abs(self.angles[i])
        ease = easing(radius)
        # More would lift the edge too fast where the next corner goes the other way.
        bank = self.cambers[i][0] if self.cambers[i] else round(max(0.9, min(3.0, 0.84 * ease / self.width)), 1)
        kerb = SLOW if radius < 60 else MEDIUM if radius < 130 else FAST
        side = LEFT if self.angles[i] > 0 else RIGHT
        return Corner(i + 1, f"Corner {i + 1}", side, [(radius, angle)], [ease, ease], bank=bank, width=self.width, kerb=kerb)

    def _fit(self, radii):
        """The corners, each as wide as wanted or as there is room for, and the length of the straight after each one."""
        least = [least_radius(angle) for angle in self.angles]
        corners = [self._corner(i, max(low, radius)) for i, (low, radius) in enumerate(zip(least, radii))]
        reaches = [corner.reach() for corner in corners]
        is_fitting = True
        while is_fitting:
            is_fitting = False
            for i, length in enumerate(self.lengths):
                k = (i + 1) % len(corners)
                while reaches[i] + reaches[k] > length - LEAST_STRAIGHT:
                    # The one that takes more of the straight gives way, if it can.
                    wide = max((j for j in (i, k) if corners[j].radius > least[j]), key=lambda j: reaches[j], default=None)
                    if wide is None:
                        raise LayoutError(f"corners {i + 1} and {k + 1} are too close together")
                    corners[wide] = self._corner(wide, max(least[wide], 0.97 * corners[wide].radius))
                    reaches[wide] = corners[wide].reach()
                    is_fitting = True
        return corners, [length - a - b for length, a, b in zip(self.lengths, reaches, reaches[1:] + reaches[:1])]

    def _lean(self, corners, straights):
        """Lets the road lean over so slowly to each camber that was asked for that no car takes off. One without the room for
        that gets smaller."""
        count = len(corners)
        squares = [min(WIDER * corner.radius + LEAST_SQUARE, MOST_SQUARE) for corner in corners]
        links = [corners[i].eases[1] + straights[i] + corners[(i + 1) % count].eases[0] for i in range(count)]

        def lift(i):
            """Of the road's middle, so that one of the edges stays as high as it is before the corner."""
            return 0.5 * self.width * self.places[i] * (math.tan(math.radians(corners[i].features["bank"])) - math.tan(math.radians(CROSSFALL)))

        def edges(i):
            """How high the right one and the left one are."""
            high = 0.5 * self.width * math.tan(math.radians(corners[i].side * corners[i].features["bank"]))
            return lift(i) + high, lift(i) - high

        def rise(one, other):
            """Of the edge that moves more."""
            return max(abs(a - b) for a, b in zip(one, other))

        def level_out(i):
            """How long a corner takes to lean over from a straight."""
            corner = corners[i]
            # `smooth` bends most at its ends, by 6 / length^2. The far end is the one with the higher speed.
            fall = 0.5 * self.width * math.tan(math.radians(corner.side * CROSSFALL))
            share = 6 * rise(edges(i), (fall, -fall)) / MOST_FALL
            return min(0.5 * share * BRAKED + math.sqrt((0.5 * share * BRAKED) ** 2 + share * squares[i]), math.sqrt(share * MOST_SQUARE))

        def has_room(i, k):
            """Whether one corner's lean can go over into the next one's, or both can level out between them."""
            fastest = max(squares[i], min(squares[k], squares[i] + BRAKED * links[i]))
            is_direct = 6 * rise(edges(i), edges(k)) * fastest <= MOST_FALL * links[i] ** 2
            return is_direct or level_out(i) + level_out(k) + TURNOVER + 75 <= links[i]

        is_fitting = True
        while is_fitting:
            is_fitting = False
            for i in range(count):
                k = (i + 1) % count
                while not has_room(i, k):
                    # Those that weren't asked for are small enough.
                    steep = max((j for j in (i, k) if (self.cambers[j] or self.places[j]) and abs(corners[j].features["bank"]) > CROSSFALL),
                                key=lambda j: abs(corners[j].features["bank"]), default=None)
                    if steep is None:
                        break
                    bank = corners[steep].features["bank"]
                    corners[steep].features["bank"] = bank - math.copysign(CAMBER_STEP, bank)
                    is_fitting = True
        for i, corner in enumerate(corners):
            corner.features["lift"] = lift(i)
            if self.cambers[i] or self.places[i]:
                corner.features["longer"] = max(0.0, level_out(i) - corner.eases[0] - 5), max(0.0, level_out(i) - corner.eases[1] - 10)

    def middles(self, line):
        """How far from the start line each point's corner has its middle."""
        return [line.corners[(i - self.first) % self.CORNER_COUNT].middle for i in range(self.CORNER_COUNT)]

    def heights(self, at):
        length, middles = at.line.length, self.middles(at.line)
        ways = [(after - before) % length for before, after in zip(middles, middles[1:] + middles[:1])]
        heights = {round(middles[i] + share * ways[i]) % length: height for i, share, height in self.hills}
        if len(set(heights.values())) < 2:
            rows = [(0.25 * i * length, next(iter(heights.values()), 0.0)) for i in range(4)]
        else:
            rows = gentle(sorted(heights.items()), length)
        if not any(self.places):
            return rows
        hills, lifts, count = Heights(rows, length), self.lifts(at.line), round(length / LIFT_STEP)
        return [(s, hills.at(s)[0] + lifts.at(s)[0]) for s in (i * length / count for i in range(count))]

    def lifts(self, line):
        """How far the cambers lift the road's middle along the lap."""
        return Blend([(s, lift) for s, _, _, lift in profile_rows(line)], line.length)

    def sectors(self, at):
        """The places on straights that are nearest to a third and to two thirds of the lap."""
        corners, length = at.line.corners, at.line.length
        links = [0.5 * (a.end + b.start) for a, b in zip(corners, corners[1:])]
        first = min(links[:-1], key=lambda s: abs(s - length / 3))
        return [first, min((s for s in links if s > first), key=lambda s: abs(s - 2 * length / 3))]

    def bumps(self, at):
        """Those of a road that is quite new, everywhere: nothing says yet where they should be stronger."""
        return [(0.0, BUMPS)]

    def ground(self, at):
        return []

    def walls(self, at):
        """Near beside the straights and far on the outside of the corners, as long as no other stretch is in the way."""
        length = at.line.length
        # The rows are four stations apart, and each looks as far as the next one.
        count = 4 * round(length / 20)
        stations = [i * length / count for i in range(count)]
        rooms = rooms_along(at.line, stations)
        result = {side: [] for side in SIDES}
        for i in range(0, count, 4):
            for side in SIDES:
                room = ROOM_USED * min(rooms[(i + k) % count][side] for k in range(-4, 5))
                if room < 0.5 * self.width + 2.5:
                    raise LayoutError(f"the track comes too close to itself at {stations[i]:.0f} m")
                wanted = NEAR_WALL
                for corner in at.line.corners:
                    if corner.side != side:
                        after = (stations[i] - corner.end) % length
                        away = 0 if corner.start <= stations[i] <= corner.end else min(after, (corner.start - stations[i]) % length)
                        wanted = max(wanted, FAR_WALL - WALL_SLOPE * away)
                result[side].append((stations[i], min(room, wanted)))
        return result

    def stands(self, at):
        return []

    def trees(self, at):
        return []
