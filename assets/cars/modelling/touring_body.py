"""The outside of the touring car: a five-door hatchback's skin, and over it a long roof with windows, as the GT3 car's.

Lengths are in m, x from the centre of mass and z from the ground. Only the left half is made here.
"""

import numpy as np

from . import gt3_body, surface
from .body import SEAM, Arch, Form, Panels, deeper
from .fittings import Skin
from .paint import Zones
from .surface import FROM_ABOVE, FROM_AHEAD, FROM_THE_SIDE, Outline, clip, rounded, rounded_edge, smooth

# From the middle of the car over the bonnet to the shoulder, and down the side to the sill, as in `gt3_body.py`.
FORM = Form(
    stations=[-2.50, -2.32, -2.10, -1.89, -1.679, -1.46, -1.20, -0.80, -0.30, 0.20, 0.50, 0.72, 0.87, 1.021, 1.20, 1.38, 1.56],
    over=[
        [(-2.590, 0.00, 0.955), (-2.20, 0.00, 0.955), (-1.60, 0.00, 0.950), (-0.80, 0.00, 0.945), (0.00, 0.00, 0.945), (0.42, 0.00, 0.942), (0.75, 0.00, 0.912),
         (1.05, 0.00, 0.872), (1.35, 0.00, 0.816), (1.62, 0.00, 0.746), (1.835, 0.00, 0.665)],
        [(-2.585, 0.21, 0.954), (-2.20, 0.22, 0.955), (-0.80, 0.22, 0.945), (0.42, 0.22, 0.942), (0.75, 0.22, 0.911), (1.05, 0.22, 0.870), (1.35, 0.21, 0.814),
         (1.62, 0.20, 0.744), (1.822, 0.19, 0.664)],
        [(-2.572, 0.42, 0.951), (-2.20, 0.44, 0.953), (-0.80, 0.44, 0.943), (0.42, 0.44, 0.938), (0.75, 0.44, 0.911), (1.05, 0.44, 0.872), (1.35, 0.42, 0.814),
         (1.60, 0.40, 0.742), (1.780, 0.38, 0.664)],
        [(-2.555, 0.60, 0.944), (-2.20, 0.64, 0.948), (-0.80, 0.65, 0.936), (0.42, 0.65, 0.930), (0.75, 0.65, 0.911), (1.021, 0.64, 0.880), (1.30, 0.62, 0.824),
         (1.55, 0.58, 0.740), (1.710, 0.54, 0.660)],
        [(-2.530, 0.73, 0.932), (-2.20, 0.80, 0.938), (-1.679, 0.83, 0.930), (-0.80, 0.80, 0.915), (0.30, 0.80, 0.908), (0.75, 0.82, 0.908), (1.021, 0.835, 0.910),
         (1.28, 0.80, 0.834), (1.48, 0.74, 0.732), (1.640, 0.685, 0.654)],
        [(-2.500, 0.815, 0.900), (-2.30, 0.880, 0.905), (-2.00, 0.930, 0.900), (-1.679, 0.943, 0.888), (-1.25, 0.918, 0.872), (-0.80, 0.895, 0.862), (-0.20, 0.888, 0.856),
         (0.30, 0.892, 0.852), (0.65, 0.918, 0.848), (1.021, 0.940, 0.828), (1.28, 0.915, 0.772), (1.45, 0.865, 0.706), (1.560, 0.812, 0.640)],
    ],
    down=[
        [(-2.520, 0.830, 0.770), (-2.30, 0.897, 0.770), (-2.00, 0.952, 0.765), (-1.679, 0.965, 0.758), (-1.25, 0.932, 0.745), (-0.80, 0.904, 0.735), (-0.20, 0.896, 0.728),
         (0.30, 0.900, 0.722), (0.65, 0.936, 0.718), (1.021, 0.965, 0.702), (1.28, 0.945, 0.660), (1.46, 0.895, 0.606), (1.585, 0.838, 0.548)],
        [(-2.530, 0.838, 0.620), (-2.30, 0.902, 0.615), (-2.00, 0.956, 0.605), (-1.679, 0.969, 0.600), (-1.25, 0.930, 0.590), (-0.80, 0.896, 0.580), (-0.20, 0.888, 0.575),
         (0.30, 0.892, 0.570), (0.65, 0.932, 0.568), (1.021, 0.969, 0.560), (1.28, 0.952, 0.530), (1.46, 0.906, 0.485), (1.600, 0.850, 0.435)],
        [(-2.530, 0.838, 0.470), (-2.30, 0.900, 0.455), (-2.00, 0.954, 0.440), (-1.679, 0.969, 0.430), (-1.25, 0.932, 0.425), (-0.80, 0.900, 0.420), (-0.20, 0.892, 0.415),
         (0.30, 0.896, 0.412), (0.65, 0.934, 0.410), (1.021, 0.969, 0.405), (1.28, 0.954, 0.385), (1.46, 0.910, 0.350), (1.606, 0.856, 0.318)],
        [(-2.515, 0.828, 0.355), (-2.30, 0.888, 0.315), (-2.00, 0.946, 0.275), (-1.679, 0.964, 0.262), (-1.25, 0.950, 0.258), (-0.80, 0.938, 0.255), (-0.20, 0.934, 0.255),
         (0.30, 0.936, 0.255), (0.65, 0.948, 0.255), (1.021, 0.964, 0.255), (1.28, 0.950, 0.245), (1.46, 0.908, 0.228), (1.606, 0.856, 0.212)],
        [(-2.480, 0.800, 0.270), (-2.30, 0.858, 0.220), (-2.00, 0.918, 0.160), (-1.679, 0.938, 0.142), (-1.25, 0.928, 0.137), (-0.80, 0.916, 0.137), (-0.20, 0.912, 0.137),
         (0.30, 0.914, 0.137), (0.65, 0.926, 0.137), (1.021, 0.942, 0.137), (1.28, 0.930, 0.138), (1.46, 0.888, 0.138), (1.590, 0.836, 0.138)],
    ],
    nose=[(1.835, 0.665), (1.898, 0.570), (1.924, 0.455), (1.930, 0.330), (1.926, 0.225), (1.910, 0.138)],
    tail=[(-2.590, 0.955), (-2.606, 0.800), (-2.616, 0.650), (-2.634, 0.500), (-2.628, 0.375), (-2.580, 0.275)],
    anchors=(0.70, -1.90),
    crisp=lambda x: np.interp(x, [-2.45, -2.0, -1.2, 0.6, 1.1, 1.45], [1.6, 2.2, 2.6, 2.6, 1.6, 0.0]),
    sill=(-1.35, 0.7),
    lip=1.6,
)


def skin(car, level):
    def swell(points, normals):
        """The arches swell softly out of the flanks: a flat edge of 3.5 cm, and then a slope over 8.5 cm."""
        points = points.copy()
        x, y, z = points.T
        for axle in (car.front, car.rear):
            far = Arch(axle).far(x, z)
            share = smooth(1 - np.clip(far - 0.035, 0, None) / 0.085)
            beside = np.where(np.abs(y) > 0.70, smooth((np.abs(normals[:, 1]) - 0.30) / 0.5), 0)
            # Softly up to the full width, or the mesh would show in the light.
            room = 0.970 - np.abs(y)
            points[:, 1] += np.sign(y) * 0.05 * np.tanh(0.5 * (room + np.sqrt(room**2 + 0.010**2)) / 0.05) * share * beside
        return points

    from .body import skin as smooth_skin

    return smooth_skin(FORM, swell, level)


# --- The roof and its windows, along the car as in `gt3_body.py` ------------------------------------------------------

HOUSE = [
    [(0.64, 0.00, 0.885), (0.49, 0.00, 0.962), (0.17, 0.00, 1.112), (-0.10, 0.00, 1.222), (-0.33, 0.00, 1.278), (-0.70, 0.00, 1.300), (-1.12, 0.00, 1.288), (-1.55, 0.00, 1.250), (-1.93, 0.00, 1.196),
     (-2.17, 0.00, 1.112), (-2.38, 0.00, 1.010), (-2.565, 0.00, 0.910)],
    [(0.625, 0.24, 0.885), (0.475, 0.24, 0.960), (0.16, 0.235, 1.108), (-0.105, 0.225, 1.218), (-0.335, 0.22, 1.274), (-0.70, 0.22, 1.296), (-1.12, 0.22, 1.284), (-1.55, 0.22, 1.246), (-1.92, 0.22, 1.192),
     (-2.162, 0.225, 1.109), (-2.372, 0.235, 1.007), (-2.557, 0.24, 0.908)],
    [(0.55, 0.46, 0.885), (0.41, 0.455, 0.952), (0.115, 0.44, 1.092), (-0.13, 0.425, 1.197), (-0.345, 0.42, 1.251), (-0.70, 0.42, 1.273), (-1.12, 0.42, 1.262), (-1.55, 0.41, 1.225), (-1.89, 0.40, 1.174),
     (-2.13, 0.41, 1.095), (-2.345, 0.43, 0.998), (-2.535, 0.445, 0.905)],
    [(0.41, 0.690, 0.885), (0.30, 0.676, 0.936), (0.04, 0.632, 1.056), (-0.18, 0.590, 1.148), (-0.37, 0.570, 1.197), (-0.70, 0.565, 1.216), (-1.12, 0.558, 1.206), (-1.55, 0.540, 1.172), (-1.84, 0.530, 1.128),
     (-2.07, 0.548, 1.062), (-2.285, 0.580, 0.980), (-2.480, 0.605, 0.900)],
    [(0.38, 0.740, 0.880), (0.27, 0.728, 0.914), (0.03, 0.700, 0.990), (-0.19, 0.670, 1.052), (-0.38, 0.654, 1.084), (-0.70, 0.650, 1.098), (-1.12, 0.644, 1.092), (-1.55, 0.628, 1.070), (-1.82, 0.618, 1.042),
     (-2.04, 0.626, 1.002), (-2.245, 0.642, 0.952), (-2.440, 0.655, 0.895)],
    [(0.36, 0.782, 0.870), (0.25, 0.784, 0.880), (0.02, 0.786, 0.884), (-0.20, 0.786, 0.886), (-0.39, 0.786, 0.888), (-0.70, 0.786, 0.892), (-1.12, 0.782, 0.900), (-1.55, 0.768, 0.910), (-1.81, 0.752, 0.915),
     (-2.02, 0.738, 0.912), (-2.21, 0.724, 0.902), (-2.400, 0.708, 0.885)],
]


def windows():
    side = lambda p: p[:, 1] > 0.50
    return {
        "windscreen": Outline(rounded([(0.74, -0.68), (0.74, 0.68), (0.31, 0.652), (0.07, 0.618), (-0.215, 0.541), (-0.250, 0.30), (-0.260, 0.0), (-0.250, -0.30), (-0.215, -0.541), (0.07, -0.618), (0.31, -0.652)],
                                      [0.01, 0.01, 0.8, 0.8, 0.05, 0.8, 1.5, 0.8, 0.05, 0.8, 0.8]), *FROM_ABOVE, lambda p: (p[:, 0] > -0.36) & (p[:, 2] > 0.80)),
        "front window": Outline(rounded([(0.205, 0.922), (0.010, 1.038), (-0.185, 1.126), (-0.38, 1.170), (-0.690, 1.174), (-0.725, 0.932)], [0.03, 0.6, 0.4, 0.5, 0.025, 0.02]), *FROM_THE_SIDE, side),
        "rear side window": Outline(rounded([(-0.795, 0.934), (-0.765, 1.175), (-1.12, 1.166), (-1.475, 1.134), (-1.700, 1.020), (-1.600, 0.965)], [0.02, 0.025, 1.0, 0.25, 0.025, 0.10]), *FROM_THE_SIDE, side),
        "rear window": Outline(rounded([(-1.985, -0.450), (-2.000, 0.0), (-1.985, 0.450), (-2.32, 0.520), (-2.440, 0.505), (-2.450, 0.0), (-2.440, -0.505), (-2.32, -0.520)], [0.05, 2.0, 0.05, 0.4, 0.05, 2.0, 0.05, 0.4]),
                               *FROM_ABOVE, lambda p: (p[:, 0] < -1.8) & (p[:, 2] > 0.80)),
    }


def lines(car):
    front, rear = Arch(car.front), Arch(car.rear)
    beside = lambda p: p[:, 1] > 0.75
    ahead = lambda p: p[:, 0] > 1.45
    behind = lambda p: p[:, 0] < -2.40
    door = lambda p: p[:, 1] > 0.70
    return {
        "front arch": Outline(front.line(), *FROM_THE_SIDE, beside),
        "rear arch": Outline(rear.line(), *FROM_THE_SIDE, beside),
        "bonnet": Outline(rounded([(0.55, -0.71), (0.60, 0.0), (0.55, 0.71), (1.05, 0.700), (1.50, 0.60), (1.70, 0.46), (1.76, 0.0), (1.70, -0.46), (1.50, -0.60), (1.05, -0.700)],
                                  [0.05, 2.0, 0.05, 1.5, 0.6, 0.15, 1.5, 0.15, 0.6, 1.5]), *FROM_ABOVE, lambda p: p[:, 2] > 0.55),
        # Both doors, of which the rear one is cut out again. Its back edge goes round the wheel.
        "front door": Outline(rounded([(0.395, 1.3), (0.425, 0.70), (0.385, 0.285), (-1.17, 0.285), (-1.28, 0.62), (-1.52, 0.835), (-1.70, 1.3)], [0.01, 0.5, 0.06, 0.10, 0.25, 0.3, 0.01]), *FROM_THE_SIDE, door),
        "rear door": Outline(rounded([(-0.770, 1.4), (-0.790, 0.70), (-0.762, 0.10), (-2.5, 0.10), (-2.5, 1.4)], [0.01, 0.6, 0.01, 0.01, 0.01]), *FROM_THE_SIDE, door),
        "mouth": Outline(rounded([(-0.62, 0.175), (0.62, 0.175), (0.545, 0.415), (-0.545, 0.415)], [0.03, 0.03, 0.05, 0.05]), *FROM_AHEAD, ahead),
        "slot": Outline(rounded([(-0.47, 0.512), (0.47, 0.512), (0.500, 0.566), (-0.500, 0.566)], [0.015, 0.015, 0.02, 0.02]), *FROM_AHEAD, ahead),
        "corner": Outline(rounded([(0.675, 0.190), (0.815, 0.200), (0.830, 0.400), (0.690, 0.360)], [0.03, 0.03, 0.03, 0.03]), *FROM_AHEAD, ahead),
        # Below the roof, whose foot goes round outside of it.
        "cockpit": Outline(rounded([(0.500, 0.0), (0.470, 0.30), (0.385, 0.55), (0.22, 0.675), (0.0, 0.722), (-1.12, 0.728), (-1.55, 0.708), (-2.00, 0.658), (-2.30, 0.598), (-2.405, 0.45), (-2.420, 0.0),
                                    (-2.405, -0.45), (-2.30, -0.598), (-2.00, -0.658), (-1.55, -0.708), (-1.12, -0.728), (0.0, -0.722), (0.22, -0.675), (0.385, -0.55), (0.470, -0.30)],
                                   [1.5, 0.4, 0.2, 0.2, 0.4, 1.0, 1.0, 0.4, 0.08, 0.10, 1.5, 0.10, 0.08, 0.4, 1.0, 1.0, 0.4, 0.2, 0.2, 0.4]), *FROM_ABOVE, lambda p: p[:, 2] > 0.70),
        "bonnet vent": Outline(rounded([(0.810, 0.200), (0.825, 0.450), (1.050, 0.415), (1.035, 0.190)], [0.030, 0.035, 0.035, 0.030]), *FROM_ABOVE, lambda p: p[:, 2] > 0.55),
        "front handle": Outline(rounded([(-0.712, 0.773), (-0.562, 0.773), (-0.562, 0.808), (-0.712, 0.808)], 0.0165, 0.003), *FROM_THE_SIDE, door),
        "rear handle": Outline(rounded([(-1.412, 0.773), (-1.262, 0.773), (-1.262, 0.808), (-1.412, 0.808)], 0.0165, 0.003), *FROM_THE_SIDE, door),
        "hatch": Outline(rounded([(-0.655, 1.2), (0.655, 1.2), (0.640, 0.62), (0.56, 0.545), (-0.56, 0.545), (-0.640, 0.62)], [0.01, 0.01, 0.08, 0.05, 0.05, 0.08]), *FROM_AHEAD, behind),
        "diffuser": Outline(rounded([(-0.66, 0.10), (0.66, 0.10), (0.60, 0.385), (-0.60, 0.385)], [0.01, 0.01, 0.05, 0.05]), *FROM_AHEAD, behind),
        "lamp": Outline(rounded([(0.585, 0.585), (0.800, 0.560), (0.872, 0.640), (0.835, 0.692), (0.640, 0.668)], [0.02, 0.03, 0.03, 0.04, 0.03]), *FROM_AHEAD, lambda p: p[:, 0] > 1.25),
        "tail lamp": Outline(rounded([(0.690, 0.735), (0.875, 0.735), (0.885, 0.862), (0.700, 0.880)], [0.02, 0.03, 0.05, 0.02]), *FROM_AHEAD, lambda p: p[:, 0] < -2.28),
    }


# How deep the walls of each hole go.
WALLS = {"mouth": 0.10, "slot": 0.05, "corner": 0.07, "diffuser": 0.06, "lamp": 0.045, "tail lamp": 0.016, "cockpit": 0.055, "bonnet vent": 0.045, "front handle": 0.017, "rear handle": 0.017}
# One wide stripe over the car's middle and a thin one on each side of it, down to these heights behind and in front.
# Only whole triangles are painted, so the ends are where none are: the hatch's lower edge, and within the slot in front.
STRIPES, STRIPES_END = ((0.0, 0.115), (0.140, 0.158)), (0.546, 0.54)


def drawn_in(line, z_too):
    """Between the wheels and at the wheels, the skin stays 3 cm inside of what the arches reach."""
    return [(x, y if y < 0.88 else 0.88 + 0.55 * (y - 0.88), z + (0.02 * float(np.interp(x, [-2.6, -1.2, 0.2], [1, 0.6, 0])) if z_too else 0)) for x, y, z in line]


FORM.over[5], FORM.over[4] = drawn_in(FORM.over[5], True), drawn_in(FORM.over[4], True)
FORM.down[:] = [drawn_in(line, k == 0) for k, line in enumerate(FORM.down)]
PANELS = ("body", "bonnet", "front door", "rear door", "hatch")


def lamp_frame(whole):
    """The plane that touches the skin in the middle of the headlamp: its place, right along the car, up and out."""
    skin = Skin(whole, (-1, 0, 0))
    middle = skin.at((0, 0.730, 0.632))
    out = surface.unit(skin.at((0, 0.730, 0.632), 1.0) - middle)
    right = np.array([-out[1], out[0], 0.0])
    right = surface.unit(right - out * (right @ out))
    return middle, right, np.cross(out, right), out


def heed(mesh):
    """Where to keep points when the skin is thinned. More gently than for the other cars: the wide and soft slopes of
    the arches need points too, or the light shows patches and streaks on them."""
    x, y, z = mesh.points.T
    is_rear_arch = (y > 0.75) & (z < 0.86) & (x > -2.4) & (x < -1.2)
    return np.clip(np.clip(0.015 * surface.turning(mesh), 0, 1) ** 0.7 * np.where(is_rear_arch, 1.3, 1.0), 0, 1)


# The panels get so many of the triangles that they had before the paint had zones, whose cuts add the rest again.
SHARE = 0.893


def build(car, add, level=4, share=SHARE):
    """Adds the skin, the roof and the glass, as `gt3_body.build`."""
    whole = skin(car, level)
    ground = surface.Ground(whole)
    outlines = lines(car)
    panels = Panels(whole)
    for name in ("front arch", "rear arch", "cockpit", "mouth", "slot", "corner", "lamp", "tail lamp", "diffuser", "front door", "bonnet", "hatch"):
        panels.take("body", name, outlines[name], 0.0 if "arch" in name else SEAM, 0.006 if "arch" in name else 0.0035)
    panels.take("front door", "rear door", outlines["rear door"])
    for door in ("front", "rear"):
        panels.take(f"{door} door", f"{door} handle", outlines[f"{door} handle"], 0.0, 0.0025)
    panels.take("bonnet", "bonnet vent", outlines["bonnet vent"], 0.0, 0.0035)
    panels.thin({"body": 4950 * share}, 0.0006, heed)
    # The panels turn slowly all over, so nearly alike everywhere.
    for name, most, care in (("bonnet", 340, 0.0015), ("front door", 490, 0.0015), ("rear door", 430, 0.0015), ("hatch", 360, 0.005), ("lamp", 60, 0.0015), ("tail lamp", 60, 0.0015)):
        panels.thin({name: most * share}, 0.0006, lambda mesh: np.clip(care * surface.turning(mesh), 0, 1))
    zones = Zones(car, STRIPES, STRIPES_END, 0.43, 0.65)
    for name in PANELS:
        mesh = panels.pieces[name]
        zones.add(add, mesh)
        for line_name, line in panels.borders(name):
            if "arch" in line_name:
                zones.add(add, surface.roll(mesh, line, rounded_edge(0.006, 0.028), down=(0, -1, 0)))
            elif line_name == "bottom":
                zones.add(add, surface.roll(mesh, line, rounded_edge(0.008, 0.03)))
            elif line_name in WALLS:
                radius = 0.0025 if "handle" in line_name else 0.0035
                zones.add(add, surface.roll(mesh, line, rounded_edge(radius)))
                add("body", "dark plastic", surface.roll(mesh, line, [(radius, radius, 90), (radius, WALLS[line_name], 90)]))
            else:
                zones.add(add, surface.roll(mesh, line, rounded_edge(0.0035)))
                add("body", "dark plastic", surface.roll(mesh, line, [(0.0035, 0.0035, 60), (0.0035 + 0.6 * SEAM, 0.010, 30)]))
    for name, most in (("mouth", 60), ("slot", 30), ("corner", 24), ("diffuser", 60), ("lamp", 40), ("tail lamp", 70), ("bonnet vent", 40), ("front handle", 16), ("rear handle", 16)):
        add("body", "dark plastic", deeper(surface.thin(panels.beyond[name], int(most * share)), WALLS[name] - 0.002))
    for name in ("front door", "rear door", "hatch"):
        behind = panels.beyond[name]
        behind = clip(behind, 0.05 - outlines["cockpit"].at(behind))
        if len(behind.triangles):
            add("body", "dark plastic", deeper(surface.thin(behind, int(60 * share)), 0.012))
    glasses = {"body": 1350, "windscreen": 50, "front window": 18, "rear side window": 18, "rear window": 30}
    roof = gt3_body.roof(add, ground, level, share, zones, gt3_body.house(level, HOUSE, 18, 0.0), windows(), glasses)
    return panels, ground, lamp_frame(whole), surface.Ground(roof)
