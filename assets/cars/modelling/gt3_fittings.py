"""What is fixed to the GT3 car's skin outside: floor with splitter and diffuser, wing, lamps, blades, mirrors and pipes."""

import numpy as np

from . import surface
from .body import Arch, deeper
from .fittings import Skin, facing, wells
from .shapes import aimed, bar, bezel, bolt, creased, dome, lathe, loft, ring, slab
from .surface import FROM_ABOVE, Mesh, evenly, grid, joined, rounded, unit


def build(car, add, panels, ground, lamp_frame, house):
    # The tyres' inner sides are further out than those of the roadster.
    wells(car, add, panels, (0.500, 0.640))
    floor(car, add)
    canards(add, ground)
    mouth(add)
    headlamps(add, panels, lamp_frame)
    openings(add, ground)
    tail_lamps(add, panels)
    diffuser(add, panels)
    wing(add, ground)
    mirrors(add, ground)
    small(add, ground, house)


def upright(line, y, half, bevel=0.0015):
    """A plate that stands along the car. The line is in x and z."""
    plate = slab(line, -half, half, bevel)
    mesh = Mesh(plate.points[:, [0, 2, 1]] + np.array([0, y, 0]), plate.triangles[:, ::-1], plate.normals[:, [0, 2, 1]])
    return creased(mesh, 30)


def floor(car, add):
    """A flat floor, whose front end is the splitter, and a skirt between the wheels that sticks out below the doors."""
    front, rear = Arch(car.front), Arch(car.rear)
    ahead, behind = front.x + front.radius + 0.012, front.x - front.radius - 0.012
    edge = rounded([(2.345, -0.55), (2.345, 0.55), (2.17, 0.88), (1.93, 0.995), (ahead, 1.010), (ahead, 0.48), (behind, 0.48), (behind, 0.990), (rear.x + rear.radius + 0.012, 0.995),
                    (rear.x + rear.radius + 0.012, 0.62), (-1.76, 0.62), (-1.76, -0.62), (rear.x + rear.radius + 0.012, -0.62), (rear.x + rear.radius + 0.012, -0.995), (behind, -0.990), (behind, -0.48),
                    (ahead, -0.48), (ahead, -1.010), (1.93, -0.995), (2.17, -0.88)],
                   [0.9, 0.9, 0.5, 0.3, 0.02, 0.01, 0.01, 0.05, 0.05, 0.01, 0.01, 0.01, 0.01, 0.05, 0.05, 0.01, 0.01, 0.02, 0.3, 0.5], 0.03)
    add("body", "dark plastic", creased(slab(edge, 0.114, 0.128, 0.004), 30), False)
    # The splitter hangs on two thin rods.
    for y in (0.30,):
        add("body", "steel", bar([(2.325, y, 0.130), (2.285, y, 0.245)], 0.0045, 6))
    # A blade along the skirt, which turns up before the rear wheel.
    line = [(0.95, 0.134), (0.90, 0.165), (-0.55, 0.170), (-0.84, 0.225), (-0.87, 0.225), (-0.87, 0.134)]
    add("body", "dark plastic", upright(line, 0.988, 0.004))


def canards(add, ground):
    """Two small wings on each corner of the nose."""
    for low, high, wide in ((0.330, 0.390, 0.080), (0.455, 0.520, 0.066)):
        rings = []
        for share in np.linspace(0, 1, 5):
            x = 2.035 - 0.205 * share
            z = low + (high - low) * share**1.6
            side = ground.side(x, z)
            out = wide * (0.25 + 0.75 * np.sin(0.5 * np.pi * min(1, 1.6 * share + 0.1)))
            out = min(out, 1.022 - side)
            rings.append(ring((x, side - 0.015 + 0.5 * (out + 0.015), z), (0, 0.5 * (out + 0.015), 0.006), (0.0010, 0, 0.0030), 6, 8))
        add("body", "dark plastic", creased(loft(rings), 40))


def mouth(add):
    """Slim bars before the radiator between two struts, and a strap to tow the car by."""
    for z, half in ((0.205, 0.450), (0.232, 0.462), (0.259, 0.474), (0.286, 0.486), (0.313, 0.496)):
        rings = [ring((2.255 - 0.075 * abs(y / 0.5) ** 2.2, y, z), (0.010, 0, 0.002), (0, 0, 0.0030), 2.4, 6) for y in np.linspace(-half, half, 7)]
        add("body", "dark plastic", loft(rings), False)
    for y in (0.170,):
        add("body", "dark plastic", loft([ring((2.268 - 0.075 * abs(y / 0.5) ** 2.2, y + 0.12 * (z - 0.17), z), (0.022, 0, 0), (0, 0.0050, 0), 3, 8) for z in (0.150, 0.26, 0.365)]))
    strap = [(2.225, -0.33, 0.200), (2.300, -0.33, 0.196), (2.325, -0.33, 0.180), (2.300, -0.33, 0.166), (2.225, -0.33, 0.172)]
    add("body", "belt", bar(strap, 0.0065, 6), False)
    # Behind the corner openings are ducts for the brakes.
    add("body", "dark plastic", loft([ring((x, y, z), (0, 0.055, 0), (0, 0, 0.055), 2, 14) for x, y, z in ((2.02, 0.66, 0.285), (1.93, 0.64, 0.285))]))


# Each lens as its place on the lamp's plane and its radius, and the line of light.
LENSES = ((-0.118, 0.004, 0.0270), (-0.048, 0.006, 0.0255), (0.016, 0.008, 0.0225))
LIGHT = [(-0.155, -0.036), (-0.090, -0.0385), (0.000, -0.0385), (0.080, -0.0310), (0.150, -0.0150), (0.190, -0.0010)]


def headlamps(add, panels, frame, lenses=LENSES, line=LIGHT):
    """Three lenses in a row, each in a frame of metal, and a line of light below them, behind a cover that carries on the
    skin."""
    from mathutils.bvhtree import BVHTree

    middle, right, up, out = frame
    add("glass", "glass", deeper(panels.pieces["lamp"], 0.001))
    dense = panels.beyond["lamp"]
    tree = BVHTree.FromPolygons(dense.points.tolist(), dense.triangles.tolist())

    def below(a, b, depth):
        """A place in the plane that touches the skin, moved this deep below the skin."""
        start = middle + a * right + b * up + 0.1 * out
        found = tree.ray_cast(start.tolist(), (-out).tolist())[0]
        return (start - 0.1 * out if found is None else np.array(found)) - depth * out

    ahead = unit(out + 0.75 * np.array([1.0, 0, 0]))
    for a, b, radius in lenses:
        place = below(a, b, 0.036)
        add("body", "alloy", aimed(bezel(radius, 0.0040, 0.015, 18, True), place, ahead))
        add("body", "alloy", aimed(lathe([(radius, 0.013), (0.66 * radius, 0.004)], 18, 60), place, ahead))
        add("body", "lamp", aimed(lathe([(0.70 * radius, 0.002), (0.70 * radius, 0.007), (0.60 * radius, 0.011), (0.34 * radius, 0.0145), (0.0, 0.016)], 14, 50), place, ahead))
    add("body", "lamp", bar([below(a, b, 0.015) for a, b in line], 0.0046, 8, 14))
    rows = [[below(a, b + inside, depth) for a, b in line] for inside, depth in ((-0.004, 0.0230), (0.004, 0.0205), (0.012, 0.0290), (0.012, 0.0440))]
    add("body", "dark plastic", facing(grid(rows), out))


def openings(add, ground):
    """Blades in the holes of bonnet, fenders and doors, and the door's handle."""
    height = ground.height
    for x in np.linspace(1.345, 1.520, 5):
        ends = np.interp(x, [1.30, 1.33, 1.56], [0.112, 0.108, 0.100]), np.interp(x, [1.33, 1.56], [0.398, 0.352])
        add("body", "dark plastic", loft([ring((x, y, height(x, y) - 0.0125), (0.0150, 0, -0.0090), (0.0014, 0, 0.0024), 2.6, 8) for y in np.linspace(*ends, 4)]))
    # Over the front wheels. They look like the edges of steps.
    for x in np.linspace(1.283, 1.478, 6):
        add("body", "dark plastic", loft([ring((x, y, height(x, y) - 0.0090), (0.0160, 0, -0.0080), (0.0012, 0, 0.0022), 2.6, 8) for y in np.linspace(0.742, 0.893, 4)]))
    for z in (0.375, 0.445, 0.515, 0.585):
        blade = []
        for x in (0.750, 0.945):
            blade.append(ring((x, ground.side(x, z) - 0.018 - 0.012 * (x < 0.8), z + 0.10 * (x - 0.85)), (0, 0.015, -0.006), (0, 0.0014, 0.0030), 2.6, 8))
        add("body", "dark plastic", loft(blade))
    skin = Skin(ground.mesh, (0, -1, 0))
    flap = lambda by: [(x, 0, z) for x, z in evenly(rounded([(-0.411 + by, 0.7040 + by), (-0.325 - by, 0.7040 + by), (-0.313 - by, 0.7310 - by), (-0.411 + by, 0.7310 - by)], [0.0125, 0.004, 0.004, 0.0125], 0.002), 26)]
    add("body", "alloy", skin.raised([(flap(0.0), -0.012), (flap(0.0), -0.0020), (flap(0.0015), -0.0005), (flap(0.0060), 0.0)], True))


def tail_lamps(add, panels):
    """In the dark panel: a long blade of light with a hook at its outer end, over a row of small cells."""
    skin = Skin(panels.dense("tail panel"), (1, 0, 0))
    # Its middle line, with half its width, as places on both sides of it.
    line = [(0.330, 0.7625, 0.0105), (0.45, 0.7620, 0.0110), (0.58, 0.7600, 0.0115), (0.675, 0.7565, 0.0120), (0.697, 0.7475, 0.0125), (0.7035, 0.7200, 0.0120), (0.7030, 0.6780, 0.0115)]
    path = np.array([p[:2] for p in line])
    along = unit(np.gradient(path, axis=0))
    along[4] = unit(np.array([0.7, -0.7]))
    across = np.stack([-along[:, 1], along[:, 0]], axis=1)

    def band(by, high):
        """Two lines beside the middle one, moved outwards by so much, and beyond its ends too."""
        half = np.array([p[2] for p in line])[:, None] + by
        middle = path + along * np.array([-by, 0, 0, 0, 0, 0, by])[:, None]
        return [[skin.at((0, *p), high) for p in middle + sign * half * across] for sign in (1, -1)]

    def ringed(*steps):
        """A strip from edge to edge over all of `steps`, each a distance from the lamp's outline and a height."""
        rows = [band(by, high)[0] for by, high in steps] + [band(by, high)[1] for by, high in reversed(steps)]
        return looking_back(creased(grid(rows), 35))

    add("body", "alloy", ringed((0.0045, -0.014), (0.0045, -0.0060), (0.0010, -0.0045)))
    add("brake_lamps", "brake lamp", ringed((0.0, -0.014), (0.0, -0.0035), (-0.0030, -0.0010)))
    for low, high in ((0.420, 0.480), (0.490, 0.550), (0.560, 0.620)):
        cell = lambda by: [(0, y, z) for y, z in rounded([(low + by, 0.692 + by), (high - by, 0.692 + by), (high - by, 0.722 - by), (low + by, 0.722 - by)], 0.0, 0.01)]
        add("brake_lamps", "brake lamp", skin.raised([(cell(0.0), -0.014), (cell(0.0), -0.0075), (cell(0.0030), -0.0050)], True))


def looking_back(mesh):
    return facing(mesh, (-1, 0, 0))


def diffuser(add, panels):
    """A ramp behind the rear axle with fins below it, two pipes over it, and the lamp for rain."""
    path = [(-1.74, 0.118), (-1.90, 0.150), (-2.06, 0.215), (-2.20, 0.300), (-2.252, 0.345), (-2.254, 0.400)]
    ramp = facing(grid([[(x, y, z) for x, z in path] for y in (0.0, 0.25, 0.50, 0.70)]), (0, 0, -1))
    # From the skin's edge behind the wheel to the ramp, seen from below.
    mesh = panels.pieces["body"]
    edge = np.concatenate([mesh.points[chain] for name, chain in panels.borders("body") if name == "bottom" and mesh.points[chain][:, 0].max() < -1.2])
    edge = edge[np.argsort(np.arctan2(edge[:, 1] - 0.5, -edge[:, 0] - 1.6))][::2] + np.array([0, 0, 0.006])
    inner = np.array([(max(x, -2.252), 0.70, np.interp(-max(x, -2.252), [-a for a, _ in path[:5]], [b for _, b in path[:5]])) for x, _, _ in edge])
    edge, inner = np.concatenate([edge[:1], edge]), np.concatenate([[(-1.68, 0.60, 0.120)], inner])
    # Past the wheel and through the tail's slots, one sees it from above too.
    under = joined([ramp, facing(grid([edge, inner]), (0, 0, -1))])
    over = under.flipped().moved((0.003, 0, 0))
    over.points[:, 2] = np.minimum(over.points[:, 2], 0.394)
    add("body", "dark plastic", joined([under, over]))
    for y in (0.13, 0.32, 0.51, 0.70):
        line = [(-1.86, 0.140), (-1.90, 0.165), (-2.215, 0.350), (-2.330, 0.365), (-2.335, 0.205), (-2.20, 0.158)]
        add("body", "dark plastic", upright(line, y, 0.0035))
    pipe = lathe([(0.041, 0.06), (0.0425, 0.0), (0.0445, -0.003), (0.0470, 0.0), (0.0480, 0.012), (0.0480, 0.14)], 24, 40)
    pipe = pipe.turned([[0, 1, 0], [1, 0, 0], [0, 0, 1]]).flipped_winding()
    add("body", "alloy", pipe.moved((-2.315, 0.068, 0.445)))
    add("body", "dark plastic", facing(grid([ring((-2.290, 0.068, 0.445), (0, size, 0), (0, 0, size), 2, 16) for size in (0.0, 0.042)], closed=True), (-1, 0, 0)))
    lamp = slab(rounded([(-0.055, -0.014), (0.055, -0.014), (0.055, 0.014), (-0.055, 0.014)], 0.006, 0.02), 0.0, 0.012, 0.002)
    add("brake_lamps", "brake lamp", creased(lamp.turned([[0, 0, -1], [-1, 0, 0], [0, 1, 0]]), 30).moved((-2.300, 0, 0.560)), False)


# --- The wing -------------------------------------------------------------------------------------------------------

WING, CHORD, SPAN, RAKE = (-2.180, 1.085), 0.285, 0.905, 0.14


def section(x, z, chord, rake, count=22):
    """A wing's outline in x and z. Its nose looks ahead, and it is curved to push the car down."""
    turn = np.linspace(0, 2 * np.pi, count, endpoint=False)
    share = 0.5 * (1 + np.cos(turn))  # 1 at the trailing edge.
    thick = 0.60 * (0.2969 * np.sqrt(share) - 0.126 * share - 0.3516 * share**2 + 0.2843 * share**3 - 0.1015 * share**4) + 0.004 * share
    curve = -0.075 * 4 * share * (1 - share)
    up = curve + np.where(turn < np.pi, thick, -thick)
    c, s = np.cos(rake), np.sin(rake)
    along = share - 0.5
    return np.stack([x - chord * (along * c - 0) - 0 * s, z + chord * (along * s + up * c)], axis=1)


def wing(add, ground):
    """On two necks that hold it from above."""
    x, z = WING
    main = section(x, z, CHORD, RAKE)
    rows = [[(a, y, b) for a, b in main] for y in np.linspace(-SPAN, SPAN, 9)]
    add("body", "dark plastic", loft(rows), False)
    # A small strip on its trailing edge.
    a, b = main[0]
    add("body", "dark plastic", bar([(a + 0.003, -SPAN, b + 0.006), (a + 0.003, SPAN, b + 0.006)], 0.006, 4), False)
    end = rounded([(x + 0.200, z - 0.105), (x + 0.175, z + 0.030), (x - 0.02, z + 0.075), (x - 0.155, z + 0.085), (x - 0.160, z - 0.105)], [0.04, 0.06, 0.3, 0.02, 0.03], 0.02)
    add("body", "dark plastic", upright(end, SPAN + 0.003, 0.004))
    for y in (0.40,):
        foot = ground.height(-1.98, y)
        neck = [(-1.915, foot - 0.01), (-1.935, foot + 0.12), (-1.985, z + 0.030), (-2.060, z + 0.062), (-2.170, z + 0.056), (-2.185, z + 0.005), (-2.105, z + 0.008), (-2.050, z - 0.030), (-2.035, foot + 0.10), (-2.050, foot - 0.01)]
        add("body", "alloy", upright(rounded(neck, [0.001, 0.3, 0.08, 0.05, 0.02, 0.01, 0.02, 0.06, 0.3, 0.001], 0.05), y, 0.005))
        shoe = rounded([(-1.895, y - 0.022), (-2.070, y - 0.022), (-2.070, y + 0.022), (-1.895, y + 0.022)], 0.012, 0.01)
        plate_ = slab(shoe, 0.0, 0.012, 0.003)
        plate_.points[:, 2] += [ground.height(px, py) - 0.004 for px, py, _ in plate_.points]
        add("body", "steel", creased(plate_, 30))


def mirrors(add, ground, place=(0.500, 0.950, 0.934)):
    x, y, z = place
    sizes = [(-0.028, 0.97), (-0.022, 1.0), (0.006, 0.97), (0.032, 0.80), (0.050, 0.52), (0.058, 0.20)]
    line = lambda along, size: ring((x + along, y, z), (0, 0.076 * size, 0), (0, 0.004 * size, 0.040 * size), 3.2, 22)
    skin = grid([line(*own) for own in sizes] + [np.repeat([(x + 0.0595, y, z)], 22, axis=0)], closed=True)
    add("body", "paint", skin if np.sum(skin.normals * (skin.points - np.array([x, y, z]))) > 0 else skin.flipped())
    glass = [line(-0.028, 0.97), line(-0.028, 0.90), line(-0.022, 0.87)]
    add("body", "dark plastic", facing(grid(glass, closed=True), (-1, 0, 0)))
    add("body", "mirror", facing(grid([glass[-1], np.repeat([(x - 0.022, y, z)], 22, axis=0)], closed=True), (-1, 0, 0)))
    foot = ground.height(x + 0.10, 0.800)
    arm = [ring(place, (long, 0, 0), (0, 0.006, -0.006), 2.4, 10) for place, long in (((x + 0.110, 0.800, foot - 0.012), 0.034), ((x + 0.085, 0.850, foot + 0.040), 0.026), ((x + 0.030, 0.925, z - 0.028), 0.020))]
    add("body", "dark plastic", loft(arm))


def small(add, ground, house):
    """A strip where the roof meets the body, pins that hold bonnet and boot, a wiper, an aerial, and two caps for fuel."""
    add("body", "dark plastic", joined([bar(line, 0.0065, 4) for line in foot(house, ground)]), False)
    for x, y in ((1.035, 0.545), (2.02, 0.300), (-1.945, 0.500), (-2.225, 0.460)):
        place, out = ground.facing(x, y)
        add("body", "steel", aimed(lathe([(0.0210, 0.0), (0.0200, 0.0022), (0.0095, 0.0030)], 20, 40), place - 0.0005 * out, out))
        add("body", "steel", aimed(dome(0.0092, 0.0075, 12, 3), place, out))
        way = unit(np.cross(out, (0, 1, 0)))
        add("body", "steel", bar([place + 0.0045 * out - 0.017 * way, place + 0.0045 * out + 0.017 * way], 0.0018, 5))
    # One arm, which rests at the lower edge of the windscreen.
    on = lambda x, y, high: house.facing(x, y)[0] + high * house.facing(x, y)[1]
    line = [(0.877, -0.06), (0.827, 0.10), (0.787, 0.27), (0.717, 0.44)]
    add("body", "dark plastic", bar([on(x, y, 0.016) for x, y in line], [0.0060, 0.0055, 0.0045, 0.0035], 6, ), False)
    add("body", "dark plastic", loft([ring(on(x, y, 0.0085), (0.0030, 0.0010, 0), (0, 0, 0.0085), 3, 6) for x, y in ((0.847, 0.02), (0.807, 0.18), (0.767, 0.32), (0.697, 0.47))]), False)
    place, out = house.facing(-0.62, 0.0)
    fin = [(-0.555, place[2] + 0.002), (-0.640, place[2] + 0.050), (-0.668, place[2] + 0.050), (-0.675, place[2] - 0.010), (-0.555, place[2] - 0.004)]
    add("body", "dark plastic", upright(fin, 0.0, 0.0045), False)
    # Air for the driver, in at the front of the roof.
    x = 0.02
    rings = [ring((x + ahead, 0, house.height(x + ahead, 0) + 0.35 * high), (0, half, 0), (0, 0, high), 3, 16) for ahead, half, high in ((0.0, 0.085, 0.020), (-0.10, 0.082, 0.022), (-0.22, 0.060, 0.014), (-0.30, 0.030, 0.004))]
    skin = grid(rings, closed=True)
    middle = np.array([-0.1, 0, rings[1].mean(axis=0)[2]])
    add("body", "dark plastic", skin if np.sum(skin.normals * (skin.points - middle)) > 0 else skin.flipped(), False)
    inner = [ring((x - by, 0, house.height(x, 0) + 0.007), (0, half, 0), (0, 0, high), 3, 16) for by, half, high in ((0.0, 0.085, 0.020), (0.0, 0.079, 0.015), (0.05, 0.070, 0.012), (0.05, 0.0, 0.0))]
    add("body", "dark plastic", facing(grid(inner, closed=True), (1, 0, 0)), False)
    place, out = ground.facing(-1.42, 0.800)
    for along in (-0.062, 0.062):
        at = ground.facing(-1.42 + along, 0.800)
        add("body", "alloy", aimed(lathe([(0.0470, 0.0), (0.0470, 0.0055), (0.0450, 0.0070), (0.0360, 0.0070), (0.0350, 0.0045)], 30, 40), at[0] - 0.0035 * at[1], at[1]), False)
        add("body", "steel", aimed(lathe([(0.0350, 0.0050), (0.0310, 0.0040), (0.0140, 0.0040), (0.0140, 0.0085), (0.0, 0.0085)], 26, 30), at[0] - 0.0035 * at[1], at[1]), False)


def foot(house, ground):
    """Where the skin of the roof goes into the body, as open lines from side to side."""
    mesh = house.mesh.both_sides()
    over = np.array([z - (ground.height(x, y) or 0.0) for x, y, z in mesh.points])
    # The two halves share the points in the middle.
    keys, first, inverse = np.unique(np.round(mesh.points, 6), axis=0, return_index=True, return_inverse=True)
    mesh = Mesh(mesh.points[first], inverse.ravel()[mesh.triangles], mesh.normals[first])
    cut = surface.clip(mesh, over[first])
    found = []
    for chain in surface.chains(surface.borders(cut)):
        line = cut.points[chain]
        kept = surface.simpler(line, 0.0008, 0.12) if chain[0] != chain[-1] else [i for i in range(0, len(line), max(1, len(line) // 90))] + [len(line) - 1]
        found.append(line[kept])
    return found
