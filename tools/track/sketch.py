"""Finds the straights and corners that somebody meant who drew a lap by hand.

Between two corners, the middle of the line that was drawn is its straightest part. So that decides where the straight
lies, and neighbouring straights meet in the points that `plan.Plan` takes.
"""
import math

from geometry import LEFT, Corner, LayoutError
from plan import LEAST_STRAIGHT, MOST_ANGLE, easing, least_radius

SAMPLES = 400
# Each sample becomes the mean of this many to both sides, which takes the shaking of a hand out.
SMOOTHED = 3
# A line may leave out what is nearer to it than this share of the lap's length.
DETAIL = 0.007
# In degrees. What turns less is meant as one straight.
SLIGHT = 8.0


def corners_of(stroke):
    """Rows of x, y and radius from the places of the pen in m. The last place joins the first one."""
    samples = smoothed(evenly(stroke))
    bends = simplified(samples)
    straights = [_straight(samples, first, last) for first, last in zip(bends, bends[1:] + bends[:1])]
    lines = []
    for bend, before, after in zip(bends, straights[-1:] + straights, straights):
        turn = _turn(before, after)
        if abs(turn) > MOST_ANGLE:
            # The straights on both sides of a hairpin are almost parallel, so a third one across its end makes it two corners.
            lines.append((samples[bend], before[1] + math.radians(0.5 * turn), 0.0))
        lines.append(after)
    lines = with_room(lines)
    if len(lines) < 3:
        raise LayoutError("draw a loop with at least 3 corners")
    return [_corner(samples, before, after) for before, after in zip(lines[-1:] + lines, lines)]


def with_room(lines):
    """Changes the straights that are too short for the corners at their ends.

    Most are left out, and their two corners become one. So a long bend that was drawn keeps as many corners as have room.
    Across the end of a hairpin, one corner would turn too far, so its two legs move apart instead."""
    lines = list(lines)
    # Hairpins beside each other can push the straight between them to and fro, so this ends some time.
    for _ in range(20 * len(lines)):
        if len(lines) < 3:
            break
        around = _around(lines)
        # Two that are almost one: the shorter one goes.
        same = [min(before, line, key=lambda it: it[2]) for before, line, _ in around if abs(_turn(before, line)) < SLIGHT]
        if same:
            lines.remove(same[0])
            continue
        room, i = min((_room(*three), i) for i, three in enumerate(around))
        if room >= 0:
            break
        before, line, after = around[i]
        if abs(_turn(before, line) + _turn(line, after)) <= MOST_ANGLE:
            lines.remove(line)
            continue
        for k, way in ((i - 1, 0.5 * room - 0.1), ((i + 1) % len(lines), 0.1 - 0.5 * room)):
            (x, y), heading, length = lines[k]
            lines[k] = (x + way * math.cos(line[1]), y + way * math.sin(line[1])), heading, length
    return lines


def _around(lines):
    """Each line with the ones before and after it."""
    return list(zip(lines[-1:] + lines, lines, lines[1:] + lines[:1]))


def _room(before, line, after):
    """What is left of a straight between the smallest corners at its ends."""
    (ax, ay), (bx, by) = _meeting(before, line), _meeting(line, after)
    length = (bx - ax) * math.cos(line[1]) + (by - ay) * math.sin(line[1])
    return length - LEAST_STRAIGHT - _least_reach(_turn(before, line)) - _least_reach(_turn(line, after))


def _least_reach(turn):
    radius = least_radius(turn)
    return Corner(0, "", LEFT, [(radius, abs(turn))], [easing(radius)] * 2).reach()


def evenly(stroke):
    """As many places as there are samples, equally far apart along the closed line."""
    ends = stroke[1:] + stroke[:1]
    pieces = [(a, b, math.dist(a, b)) for a, b in zip(stroke, ends) if a != b]
    step = sum(size for *_, size in pieces) / SAMPLES
    result, rest = [], 0.0
    for a, b, size in pieces:
        while rest < size and len(result) < SAMPLES:
            result.append((a[0] + (b[0] - a[0]) * rest / size, a[1] + (b[1] - a[1]) * rest / size))
            rest += step
        rest -= size
    if len(result) < SAMPLES:
        raise LayoutError("draw a loop")
    return result


def smoothed(places):
    count = 2 * SMOOTHED + 1
    return [tuple(sum(places[(i + k) % len(places)][axis] for k in range(-SMOOTHED, SMOOTHED + 1)) / count for axis in (0, 1))
            for i in range(len(places))]


def simplified(places):
    """The indices of the few places whose polygon is close to all others (Douglas and Peucker's way)."""
    n = len(places)
    tolerance = DETAIL * sum(math.dist(a, b) for a, b in zip(places, places[1:] + places[:1]))
    first = max(range(n), key=lambda i: math.dist(places[i], places[0]))
    second = max(range(n), key=lambda i: math.dist(places[i], places[first]))
    kept, open_ones = {first, second}, [(first, second), (second, first)]
    while open_ones:
        a, b = open_ones.pop()
        between = [(a + k) % n for k in range(1, (b - a) % n)]
        far = max(between, key=lambda i: _distance(places[i], places[a], places[b]), default=None)
        if far is not None and _distance(places[far], places[a], places[b]) > tolerance:
            kept.add(far)
            open_ones += [(a, far), (far, b)]
    return sorted(kept)


def _distance(place, a, b):
    """From the piece of a line between `a` and `b`."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    t = ((place[0] - a[0]) * dx + (place[1] - a[1]) * dy) / (dx * dx + dy * dy or 1.0)
    t = max(0.0, min(1.0, t))
    return math.dist(place, (a[0] + t * dx, a[1] + t * dy))


def _straight(samples, first, last):
    """A place on the straight between two bends, its heading and its length: the line that fits the middle half of the
    way best."""
    n = len(samples)
    count = (last - first) % n
    middle = [samples[(first + k) % n] for k in range(count // 4, count - count // 4 + 1)]
    x, y = (sum(place[axis] for place in middle) / len(middle) for axis in (0, 1))
    along = sum((p[0] - x) ** 2 - (p[1] - y) ** 2 for p in middle)
    across = sum(2 * (p[0] - x) * (p[1] - y) for p in middle)
    heading = 0.5 * math.atan2(across, along)
    # The fit doesn't know which way one drives.
    start, end = samples[first], samples[last]
    if (end[0] - start[0]) * math.cos(heading) + (end[1] - start[1]) * math.sin(heading) < 0:
        heading += math.pi
    return (x, y), heading, math.dist(start, end)


def _turn(before, after):
    """From one straight to the next in degrees, positive to the left."""
    return (math.degrees(after[1] - before[1]) + 180) % 360 - 180


def _meeting(before, after):
    (ax, ay), a, _ = before
    (bx, by), b, _ = after
    way = ((bx - ax) * math.sin(b) - (by - ay) * math.cos(b)) / math.sin(b - a)
    return ax + way * math.cos(a), ay + way * math.sin(a)


def _corner(samples, before, after):
    """Where two straights meet, and the radius of the arc between them that passes as near as what was drawn."""
    corner = _meeting(before, after)
    passed = min(math.dist(corner, place) for place in samples)
    return (*corner, passed / (1 / math.cos(math.radians(0.5 * _turn(before, after))) - 1))
