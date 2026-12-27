"""What is fixed to the touring car's skin outside: floor with splitter and diffuser, wing, lamps, blades, mirrors, pipe."""

import numpy as np

from . import surface
from .body import Arch
from .fittings import Skin, facing, wells
from .gt3_fittings import foot, headlamps, looking_back, mirrors, section, upright
from .shapes import aimed, bar, bolt, creased, dome, lathe, loft, ring, slab
from .surface import evenly, grid, joined, rounded, unit


def build(car, add, panels, ground, lamp_frame, house):
    wells(car, add, panels, (0.520, 0.560), True)
    floor(car, add)
    mouth(add)
    # Two lenses in the wide end of the lamp, and the light along its lower edge.
    headlamps(add, panels, lamp_frame, ((-0.088, 0.004, 0.0310), (-0.006, 0.004, 0.0285)), LIGHT)
    tail_lamps(add, panels)
    diffuser(add, panels)
    wing(add)
    mirrors(add, ground, (0.320, 0.965, 1.010))
    handles(add, ground)
    small(add, ground, house)


def floor(car, add):
    """A flat floor, whose front end is the splitter, and a blade along the sill."""
    front, rear = Arch(car.front), Arch(car.rear)
    ahead, behind, back = front.x + front.radius + 0.012, front.x - front.radius - 0.012, rear.x + rear.radius + 0.012
    half = [(1.973, 0.0), (1.963, 0.45), (1.855, 0.74), (1.66, 0.905), (ahead, 0.965), (ahead, 0.48), (behind, 0.48), (behind, 0.955), (back, 0.955), (back, 0.55), (-2.10, 0.55)]
    edge = rounded(half + [(x, -y) for x, y in half[:0:-1]], 0.02, 0.03)
    add("body", "dark plastic", creased(slab(edge, 0.112, 0.128, 0.004), 30), False)
    add("body", "steel", bar([(1.950, 0.34, 0.128), (1.905, 0.34, 0.240)], 0.0045, 6))
    line = [(0.56, 0.130), (0.52, 0.160), (-1.17, 0.164), (-1.245, 0.205), (-1.265, 0.205), (-1.265, 0.130)]
    add("body", "dark plastic", upright(line, 0.950, 0.004))


def mouth(add):
    """Bars before the radiator between two struts, one blade in the slot above, and a strap to tow the car by."""
    at = lambda y: -0.085 * abs(y / 0.5) ** 2.2
    for z in (0.215, 0.250, 0.285, 0.320, 0.355, 0.390):
        half = 0.615 - 0.31 * (z - 0.175)
        add("body", "dark plastic", loft([ring((1.878 + at(y), y, z), (0.010, 0, 0.002), (0, 0, 0.0030), 2.4, 6) for y in np.linspace(-half, half, 7)]), False)
    add("body", "dark plastic", loft([ring((1.888 + at(0.2), 0.2, z), (0.018, 0, 0), (0, 0.0050, 0), 3, 8) for z in (0.150, 0.29, 0.430)]))
    add("body", "dark plastic", loft([ring((1.878 + at(y), y, 0.539), (0.014, 0, 0.002), (0, 0, 0.0045), 2.4, 8) for y in np.linspace(-0.49, 0.49, 7)]), False)
    strap = [(1.850, -0.38, 0.200), (1.920, -0.38, 0.196), (1.945, -0.38, 0.180), (1.920, -0.38, 0.166), (1.850, -0.38, 0.172)]
    add("body", "belt", bar(strap, 0.0065, 6), False)
    # Behind the corner openings are ducts for the brakes.
    add("body", "dark plastic", loft([ring((x, y, z), (0, 0.055, 0), (0, 0, 0.060), 2, 14) for x, y, z in ((1.635, 0.745, 0.295), (1.55, 0.72, 0.295))]))


# On the plane that touches the lamp's middle, as `headlamps` wants it.
LIGHT = [(-0.150, -0.0400), (-0.080, -0.0440), (0.000, -0.0440), (0.070, -0.0330), (0.125, -0.0110)]


def tail_lamps(add, panels):
    """A band of light round a dark field, with two cells in it. All follow the skin round the car's corner, where a place
    seen from behind says little about how far along the side it is. So lengths are measured on the skin."""
    skin = Skin(panels.dense("tail lamp"), (1, 0, 0))
    edge = max(surface.chains(surface.borders(skin.mesh)), key=len)
    whole = evenly(skin.mesh.points[edge], 24)
    along = unit(np.roll(whole, -1, axis=0) - np.roll(whole, 1, axis=0))
    out = np.array([skin.near(p, 1.0) - skin.near(p) for p in whole])
    inward = unit(np.cross(out, along))
    # The cut leaves 3.5 mm to the body, and the frame begins there.
    inward *= np.sign(np.sum(inward * (whole.mean(axis=0) - whole)))

    def across(z):
        """The skin from the hatch round the corner at this height, and how far each place is along it."""
        middle, places = np.array([-2.34, 0.70, z]), []
        for angle in np.radians(np.arange(6.0, 100.0, 0.5)):
            way = np.array([-np.cos(angle), np.sin(angle), 0.0])
            found = skin.tree.ray_cast((middle + way).tolist(), (-way).tolist())[0]
            if found is not None:
                places.append(np.array(found))
        places = np.array(places)
        return places, np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(places, axis=0), axis=1))])

    def band(*lines):
        rows = [[skin.near(p, high) for p in whole + by * inward] for by, high in lines]
        return creased(grid(rows, closed=True), 40)

    outward = lambda mesh: mesh if np.sum(mesh.normals * (mesh.points - (-2.30, 0.70, 0.80))) > 0 else mesh.flipped()
    add("body", "dark plastic", outward(band((-0.001, -0.016), (0.001, -0.0050), (0.004, -0.0050), (0.005, -0.016))))
    add("brake_lamps", "brake lamp", outward(band((0.0045, -0.014), (0.0055, -0.0020), (0.0190, -0.0020), (0.0200, -0.014))))
    for low, high in ((0.770, 0.796), (0.808, 0.836)):
        path, far = across(0.5 * (low + high))
        # Within the band of light, and with more places where the corner is round.
        at = far[-1] - 0.026 - np.array([1, 1, 0.78, 0.60, 0.46, 0.30, 0, 0]) * (far[-1] - 0.052)
        places = np.stack([np.interp(at, far, path[:, k]) for k in range(3)], axis=1)
        rows = [[skin.near((x, y, z), up if 0 < i < len(at) - 1 else -0.016) for i, (x, y, _) in enumerate(places)] for z, up in ((low, -0.016), (low, -0.0050), (high, -0.0050), (high, -0.016))]
        add("brake_lamps", "brake lamp", outward(creased(grid(rows), 35)))


def diffuser(add, panels):
    """A ramp behind the rear axle with fins below it, one pipe that comes out of it, and the lamp for rain."""
    path = [(-2.08, 0.118), (-2.24, 0.150), (-2.40, 0.215), (-2.55, 0.300), (-2.606, 0.345), (-2.608, 0.380)]
    ramp = facing(grid([[(x, y, z) for x, z in path] for y in (0.0, 0.25, 0.45, 0.62)]), (0, 0, -1))
    mesh = panels.pieces["body"]
    edge = np.concatenate([mesh.points[chain] for name, chain in panels.borders("body") if name == "bottom" and mesh.points[chain][:, 0].max() < -1.6])
    # The hole for the inside ends there, too, but higher.
    edge = edge[edge[:, 2] < 0.5]
    edge = edge[np.argsort(np.arctan2(edge[:, 1] - 0.5, -edge[:, 0] - 1.98))][::2] + np.array([0, 0, 0.006])
    low = lambda x: (max(x, -2.606), 0.62, np.interp(-max(x, -2.606), [-a for a, _ in path[:5]], [b for _, b in path[:5]]))
    inner = np.array([low(x) for x, _, _ in edge])
    edge, inner = np.concatenate([edge[:1], edge]), np.concatenate([[(-2.06, 0.55, 0.120)], inner])
    under = joined([ramp, facing(grid([edge, inner]), (0, 0, -1))])
    over = under.flipped().moved((0.0015, 0, 0))
    over.points[:, 2] = np.minimum(over.points[:, 2], 0.374)
    add("body", "dark plastic", joined([under, over]))
    for y in (0.13, 0.31, 0.50):
        line = [(-2.20, 0.140), (-2.24, 0.165), (-2.555, 0.350), (-2.655, 0.360), (-2.660, 0.205), (-2.54, 0.158)]
        add("body", "dark plastic", upright(line, y, 0.0035))
    pipe = lathe([(0.046, 0.06), (0.0475, 0.0), (0.0495, -0.003), (0.0520, 0.0), (0.0530, 0.012), (0.0530, 0.16)], 28, 40)
    pipe = pipe.turned([[0, 1, 0], [1, 0, 0], [0, 0, 1]]).flipped_winding()
    place = np.array([-2.650, -0.405, 0.300])
    add("body", "alloy", pipe.moved(place), False)
    add("body", "dark plastic", facing(grid([ring(place + (0.025, 0, 0), (0, size, 0), (0, 0, size), 2, 16) for size in (0.0, 0.047)], closed=True), (-1, 0, 0)), False)
    lamp = slab(rounded([(-0.055, -0.014), (0.055, -0.014), (0.055, 0.014), (-0.055, 0.014)], 0.006, 0.1), 0.0, 0.012, 0.002)
    add("brake_lamps", "brake lamp", creased(lamp.turned([[0, 0, -1], [-1, 0, 0], [0, 1, 0]]), 30).moved((-2.632, 0, 0.450)), False)


def wing(add):
    """On the edge of the roof, as wide as it, between two small end plates."""
    main = section(-2.10, 1.232, 0.235, np.radians(6))
    add("body", "dark plastic", loft([[(a, y, b) for a, b in main] for y in np.linspace(-0.60, 0.60, 7)]), False)
    a, b = main[0]
    add("body", "dark plastic", bar([(a + 0.003, -0.60, b + 0.005), (a + 0.003, 0.60, b + 0.005)], 0.005, 4), False)
    end = rounded([(-1.950, 1.165), (-1.975, 1.247), (-2.255, 1.300), (-2.265, 1.165)], [0.03, 0.05, 0.03, 0.03], 0.02)
    add("body", "dark plastic", upright(end, 0.603, 0.004))
    neck = rounded([(-1.88, 1.165), (-1.95, 1.222), (-2.11, 1.230), (-2.06, 1.110)], [0.01, 0.03, 0.02, 0.01], 0.02)
    add("body", "dark plastic", upright(neck, 0.36, 0.006))


def handles(add, ground):
    """A flap of metal in each door, with room for the fingers before it."""
    skin = Skin(ground.mesh, (0, -1, 0))
    for back in (-0.708, -1.408):
        flap = lambda by: [(x + back + 0.411, 0, z + 0.073) for x, z in evenly(rounded([(-0.411 + by, 0.7040 + by), (-0.325 - by, 0.7040 + by), (-0.313 - by, 0.7310 - by), (-0.411 + by, 0.7310 - by)], [0.0125, 0.004, 0.004, 0.0125], 0.002), 26)]
        add("body", "alloy", skin.raised([(flap(0.0), -0.012), (flap(0.0), -0.0020), (flap(0.0015), -0.0005), (flap(0.0060), 0.0)], True))


def small(add, ground, house):
    """Blades in the bonnet's outlets, a strip where the roof meets the body, pins that hold bonnet and hatch, a wiper, an
    aerial, a scoop on the roof, and a cap for fuel."""
    for x in np.linspace(0.850, 1.010, 5):
        ends = np.interp(x, [0.81, 1.05], [0.193, 0.183]), np.interp(x, [0.81, 1.05], [0.452, 0.418])
        add("body", "dark plastic", loft([ring((x, y, ground.height(x, y) - 0.0125), (0.0150, 0, -0.0080), (0.0014, 0, 0.0024), 2.6, 8) for y in np.linspace(*ends, 4)]))
    add("body", "dark plastic", joined([bar(line, 0.0065, 4) for line in foot(house, ground)]), False)
    for x, y in ((0.625, 0.600), (1.655, 0.380)):
        place, out = ground.facing(x, y)
        add("body", "steel", aimed(lathe([(0.0210, 0.0), (0.0200, 0.0022), (0.0095, 0.0030)], 20, 40), place - 0.0005 * out, out))
        add("body", "steel", aimed(dome(0.0092, 0.0075, 12, 3), place, out))
        way = unit(np.cross(out, (0, 1, 0)))
        add("body", "steel", bar([place + 0.0045 * out - 0.017 * way, place + 0.0045 * out + 0.017 * way], 0.0018, 5))
    on = lambda x, y, high: house.facing(x, y)[0] + high * house.facing(x, y)[1]
    line = [(0.512, -0.06), (0.496, 0.10), (0.462, 0.27), (0.400, 0.41)]
    add("body", "dark plastic", bar([on(x, y, 0.016) for x, y in line], [0.0060, 0.0055, 0.0045, 0.0035], 6), False)
    add("body", "dark plastic", loft([ring(on(x, y, 0.0085), (0.0030, 0.0010, 0), (0, 0, 0.0085), 3, 6) for x, y in ((0.503, 0.02), (0.480, 0.18), (0.445, 0.32), (0.385, 0.43))]), False)
    x = -1.55
    high = house.height(x, 0)
    fin = [(x + 0.065, high + 0.002), (x - 0.020, high + 0.050), (x - 0.048, high + 0.050), (x - 0.055, high - 0.012), (x + 0.065, high - 0.004)]
    add("body", "dark plastic", upright(fin, 0.0, 0.0045), False)
    x = -0.38
    rings = [ring((x + ahead, 0, house.height(x + ahead, 0) + 0.35 * high), (0, half, 0), (0, 0, high), 3, 16) for ahead, half, high in ((0.0, 0.105, 0.022), (-0.10, 0.100, 0.024), (-0.24, 0.072, 0.015), (-0.34, 0.036, 0.004))]
    skin = grid(rings, closed=True)
    middle = np.array([x - 0.12, 0, rings[1].mean(axis=0)[2]])
    add("body", "dark plastic", skin if np.sum(skin.normals * (skin.points - middle)) > 0 else skin.flipped(), False)
    inner = [ring((x - by, 0, house.height(x, 0) + 0.0077), (0, half, 0), (0, 0, high), 3, 16) for by, half, high in ((0.0, 0.105, 0.022), (0.0, 0.098, 0.016), (0.05, 0.088, 0.013), (0.05, 0.0, 0.0))]
    add("body", "dark plastic", facing(grid(inner, closed=True), (1, 0, 0)), False)
    # On the right rear shoulder.
    skin = Skin(ground.mesh, (0, -1, 0))
    place, out = skin.at((-2.02, 0, 0.835)), unit(skin.at((-2.02, 0, 0.835), 1.0) - skin.at((-2.02, 0, 0.835)))
    place, out = place * (1, -1, 1), out * (1, -1, 1)
    base = place - 0.0035 * out
    add("body", "alloy", aimed(lathe([(0.0560, 0.0), (0.0560, 0.0060), (0.0540, 0.0080), (0.0430, 0.0080), (0.0420, 0.0050)], 34, 40), base, out), False)
    add("body", "steel", aimed(lathe([(0.0420, 0.0055), (0.0370, 0.0045), (0.0160, 0.0045), (0.0160, 0.0090), (0.0, 0.0090)], 28, 30), base, out), False)
