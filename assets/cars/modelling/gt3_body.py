"""The outside of the GT3 car: a skin like the roadster's, and over it a roof with windows, which has a skin of its own.

Lengths are in m, x from the centre of mass and z from the ground. Only the left half is made here.
"""

import numpy as np

from . import surface
from .body import SEAM, Arch, Form, Panels, deeper
from .surface import FROM_ABOVE, FROM_AHEAD, FROM_THE_SIDE, Mesh, Outline, clip, joined, rounded, rounded_edge, smooth, spline

# --- The skin below the windows -------------------------------------------------------------------------------------
#
# The lines are as in `body.py`: over the top from the middle (0) to the shoulder (5), and down the side to the sill.

FORM = Form(
    stations=[-2.20, -2.03, -1.80, -1.54, -1.297, -1.05, -0.75, -0.35, 0.10, 0.50, 0.80, 1.02, 1.21, 1.403, 1.60, 1.80, 1.97],
    over=[
        [(-2.325, 0.00, 0.862), (-2.00, 0.00, 0.866), (-1.60, 0.00, 0.872), (-1.20, 0.00, 0.875), (-0.60, 0.00, 0.875), (0.00, 0.00, 0.875), (0.50, 0.00, 0.875),
         (0.85, 0.00, 0.868), (1.20, 0.00, 0.840), (1.50, 0.00, 0.800), (1.80, 0.00, 0.742), (2.05, 0.00, 0.672), (2.235, 0.00, 0.590)],
        [(-2.318, 0.21, 0.861), (-2.00, 0.22, 0.866), (-1.60, 0.23, 0.872), (-0.60, 0.23, 0.875), (0.50, 0.23, 0.874), (0.85, 0.23, 0.867), (1.20, 0.22, 0.838),
         (1.50, 0.21, 0.797), (1.80, 0.20, 0.739), (2.05, 0.19, 0.669), (2.222, 0.18, 0.588)],
        [(-2.305, 0.42, 0.858), (-2.00, 0.44, 0.864), (-1.60, 0.46, 0.873), (-1.20, 0.47, 0.877), (-0.60, 0.47, 0.874), (0.50, 0.46, 0.866), (0.85, 0.45, 0.858),
         (1.20, 0.44, 0.822), (1.50, 0.42, 0.780), (1.80, 0.40, 0.724), (2.02, 0.375, 0.660), (2.180, 0.35, 0.588)],
        [(-2.285, 0.58, 0.852), (-2.00, 0.64, 0.862), (-1.60, 0.68, 0.879), (-1.20, 0.69, 0.882), (-0.60, 0.68, 0.868), (0.00, 0.67, 0.860), (0.50, 0.665, 0.856),
         (0.85, 0.67, 0.846), (1.15, 0.67, 0.828), (1.403, 0.66, 0.812), (1.65, 0.63, 0.775), (1.87, 0.58, 0.715), (2.120, 0.51, 0.592)],
        [(-2.255, 0.69, 0.842), (-2.00, 0.79, 0.862), (-1.65, 0.86, 0.886), (-1.297, 0.875, 0.890), (-0.90, 0.85, 0.868), (-0.50, 0.79, 0.850), (0.00, 0.765, 0.843),
         (0.50, 0.77, 0.838), (0.85, 0.80, 0.845), (1.15, 0.835, 0.862), (1.403, 0.850, 0.865), (1.65, 0.825, 0.826), (1.85, 0.76, 0.750), (2.050, 0.665, 0.598)],
        [(-2.200, 0.78, 0.815), (-2.03, 0.88, 0.830), (-1.65, 0.965, 0.835), (-1.297, 0.985, 0.828), (-0.90, 0.945, 0.803), (-0.50, 0.875, 0.788), (0.00, 0.850, 0.780),
         (0.50, 0.855, 0.776), (0.85, 0.895, 0.786), (1.15, 0.945, 0.803), (1.403, 0.968, 0.798), (1.65, 0.945, 0.748), (1.83, 0.880, 0.675), (1.970, 0.800, 0.588)],
    ],
    down=[
        [(-2.210, 0.795, 0.715), (-2.03, 0.905, 0.715), (-1.65, 0.993, 0.715), (-1.297, 1.007, 0.712), (-0.90, 0.970, 0.695), (-0.50, 0.888, 0.680), (0.00, 0.860, 0.672),
         (0.50, 0.867, 0.668), (0.85, 0.920, 0.676), (1.15, 0.980, 0.685), (1.403, 0.999, 0.680), (1.65, 0.975, 0.640), (1.84, 0.910, 0.575), (1.995, 0.825, 0.500)],
        [(-2.205, 0.800, 0.585), (-2.03, 0.912, 0.575), (-1.65, 1.000, 0.570), (-1.297, 1.012, 0.565), (-0.90, 0.968, 0.550), (-0.50, 0.876, 0.540), (0.00, 0.845, 0.535),
         (0.50, 0.853, 0.530), (0.85, 0.915, 0.538), (1.15, 0.988, 0.545), (1.403, 1.008, 0.545), (1.65, 0.985, 0.510), (1.85, 0.923, 0.455), (2.010, 0.838, 0.395)],
        [(-2.190, 0.800, 0.460), (-2.03, 0.908, 0.440), (-1.65, 1.000, 0.420), (-1.297, 1.012, 0.415), (-0.90, 0.970, 0.405), (-0.50, 0.885, 0.395), (0.00, 0.858, 0.390),
         (0.50, 0.866, 0.388), (0.85, 0.925, 0.390), (1.15, 0.988, 0.395), (1.403, 1.008, 0.395), (1.65, 0.987, 0.370), (1.85, 0.926, 0.335), (2.018, 0.842, 0.295)],
        [(-2.170, 0.790, 0.350), (-2.03, 0.892, 0.310), (-1.65, 0.990, 0.265), (-1.297, 1.004, 0.255), (-0.90, 0.985, 0.252), (-0.50, 0.965, 0.250), (0.00, 0.958, 0.250),
         (0.50, 0.958, 0.250), (0.85, 0.968, 0.250), (1.15, 0.982, 0.250), (1.403, 0.998, 0.250), (1.65, 0.978, 0.236), (1.85, 0.920, 0.215), (2.018, 0.838, 0.200)],
        [(-2.140, 0.765, 0.260), (-2.03, 0.860, 0.215), (-1.65, 0.960, 0.155), (-1.297, 0.975, 0.140), (-0.90, 0.962, 0.137), (-0.50, 0.943, 0.137), (0.00, 0.935, 0.137),
         (0.50, 0.935, 0.137), (0.85, 0.945, 0.137), (1.15, 0.960, 0.137), (1.403, 0.976, 0.138), (1.65, 0.956, 0.138), (1.85, 0.898, 0.138), (2.000, 0.818, 0.138)],
    ],
    nose=[(2.235, 0.590), (2.282, 0.500), (2.302, 0.400), (2.308, 0.300), (2.302, 0.205), (2.285, 0.138)],
    tail=[(-2.325, 0.862), (-2.322, 0.730), (-2.300, 0.600), (-2.285, 0.470), (-2.265, 0.360), (-2.215, 0.265)],
    anchors=(0.90, -0.90),
    crisp=lambda x: np.interp(x, [-2.10, -1.70, -1.20, 0.90, 1.30, 1.70], [2.4, 2.0, 2.2, 2.2, 1.6, 0.0]),
    sill=(-0.9, 1.0),
    lip=2.6,
)


def skin(car, level):
    def swell(points, normals):
        points = points.copy()
        x, y, z = points.T
        for axle in (car.front, car.rear):
            far = Arch(axle).far(x, z)
            share = smooth(1 - np.clip(far, 0, None) / 0.07)
            beside = np.where(np.abs(y) > 0.8, smooth((np.abs(normals[:, 1]) - 0.35) / 0.5), 0)
            points[:, 1] += np.sign(y) * 0.006 * share * beside
        return points

    from .body import skin as smooth_skin

    return smooth_skin(FORM, swell, level)


# --- The roof and its windows ---------------------------------------------------------------------------------------
#
# Lines along the car again, from the middle of the roof to the foot of the side windows, which is below the skin. Each goes
# from where the windscreen leaves the bonnet, over the roof, and down to the boot.

HOUSE = [
    [(0.98, 0.00, 0.800), (0.84, 0.00, 0.866), (0.55, 0.00, 1.014), (0.27, 0.00, 1.138), (0.08, 0.00, 1.199), (-0.15, 0.00, 1.228), (-0.40, 0.00, 1.227), (-0.70, 0.00, 1.173),
     (-1.05, 0.00, 1.056), (-1.45, 0.00, 0.943), (-1.80, 0.00, 0.866), (-1.98, 0.00, 0.820)],
    [(0.96, 0.22, 0.800), (0.82, 0.22, 0.866), (0.54, 0.22, 1.010), (0.265, 0.215, 1.133), (0.075, 0.21, 1.195), (-0.15, 0.205, 1.224), (-0.40, 0.205, 1.223), (-0.70, 0.205, 1.163),
     (-1.05, 0.215, 1.052), (-1.45, 0.22, 0.940), (-1.79, 0.22, 0.864), (-1.97, 0.22, 0.820)],
    [(0.89, 0.43, 0.800), (0.76, 0.43, 0.864), (0.505, 0.425, 0.995), (0.25, 0.405, 1.112), (0.065, 0.395, 1.174), (-0.15, 0.39, 1.205), (-0.40, 0.39, 1.204), (-0.70, 0.39, 1.138),
     (-1.05, 0.40, 1.036), (-1.44, 0.405, 0.932), (-1.76, 0.40, 0.861), (-1.93, 0.40, 0.815)],
    [(0.79, 0.62, 0.795), (0.68, 0.612, 0.852), (0.455, 0.588, 0.966), (0.225, 0.550, 1.073), (0.05, 0.526, 1.124), (-0.15, 0.518, 1.145), (-0.40, 0.518, 1.143), (-0.70, 0.522, 1.088),
     (-1.05, 0.535, 0.996), (-1.42, 0.535, 0.912), (-1.70, 0.520, 0.852), (-1.85, 0.510, 0.812)],
    [(0.765, 0.66, 0.785), (0.66, 0.652, 0.830), (0.445, 0.632, 0.915), (0.22, 0.599, 0.995), (0.05, 0.581, 1.033), (-0.15, 0.575, 1.048), (-0.40, 0.575, 1.046), (-0.70, 0.581, 1.006),
     (-1.05, 0.596, 0.938), (-1.41, 0.590, 0.876), (-1.67, 0.568, 0.828), (-1.80, 0.552, 0.800)],
    [(0.75, 0.695, 0.770), (0.65, 0.692, 0.795), (0.44, 0.690, 0.815), (0.22, 0.688, 0.825), (0.05, 0.686, 0.828), (-0.15, 0.684, 0.830), (-0.40, 0.684, 0.830), (-0.70, 0.684, 0.828),
     (-1.05, 0.676, 0.822), (-1.40, 0.652, 0.812), (-1.64, 0.618, 0.795), (-1.76, 0.595, 0.780)],
]
PIECES = 15
# All of the above, and the windows, are so much further ahead.
AHEAD = 0.066


def house(level, lines=HOUSE, pieces=PIECES, ahead=AHEAD):
    """The left half of the roof's skin, down to its foot below the body's."""
    across = len(lines)
    share = np.linspace(0, 1, pieces + 1)
    places = {}
    for j, line in enumerate(lines):
        line = (np.array(line) + (ahead, 0, 0))[::-1]
        # Every line has as many places, and each has its own share of the way.
        at = np.linspace(0, 1, len(line))
        curves = [spline(at, line[:, i]) for i in range(3)]
        for i, s in enumerate(share):
            places[i, j] = np.array([curve(s) for curve in curves])
    index, wanted = {}, []
    for side in (1, -1):
        for i in range(pieces + 1):
            for j in range(across):
                key = (i, j, side if j else 1)
                if key not in index:
                    index[key] = len(wanted)
                    wanted.append(places[i, j] * np.array([1, side if j else 0, 1]))
    quads = []
    for side in (1, -1):
        at = lambda i, j: index[i, j, side if j else 1]
        for i in range(pieces):
            for j in range(across - 1):
                four = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]
                quads.append(four if side > 0 else four[::-1])
    wanted, quads = np.array(wanted), np.array(quads)
    points = wanted.copy()
    # The edge over the side windows is a little crisp.
    sharp = {(index[i, 3, side], index[i + 1, 3, side]): 1.0 for side in (1, -1) for i in range(pieces)}
    for _ in range(4):
        reached, _ = surface.catmull_clark(points, quads, sharp, 3)
        points += 0.9 * (wanted - reached[: len(wanted)])
    points, quads = surface.catmull_clark(points, quads, sharp, level)
    points[np.abs(points[:, 1]) < 1e-7, 1] = 0.0
    whole = Mesh(points, surface.halves(quads))
    left = whole.triangles[points[whole.triangles][:, :, 1].min(axis=1) > -1e-9]
    return Mesh(points, left, whole.normals).compacted()


def windows():
    high = lambda p: p[:, 2] > 0.70
    result = {
        "windscreen": Outline(rounded([(1.10, -0.60), (1.10, 0.60), (0.66, 0.590), (0.42, 0.564), (0.085, 0.492), (0.060, 0.30), (0.052, 0.0), (0.060, -0.30), (0.085, -0.492), (0.42, -0.564), (0.66, -0.590)],
                                      [0.01, 0.01, 0.8, 0.8, 0.045, 0.8, 1.5, 0.8, 0.045, 0.8, 0.8]), *FROM_ABOVE, lambda p: (p[:, 0] > 0.0) & high(p)),
        "side window": Outline(rounded([(0.605, 0.80), (0.530, 0.905), (0.190, 1.066), (0.02, 1.107), (-0.15, 1.124), (-0.40, 1.124), (-0.462, 0.80)], [0.01, 0.05, 0.6, 0.6, 0.8, 0.035, 0.01]),
                               *FROM_THE_SIDE, lambda p: p[:, 1] > 0.50),
        "quarter window": Outline(rounded([(-0.548, 0.80), (-0.520, 1.096), (-0.72, 1.052), (-1.03, 0.968), (-1.20, 0.922), (-1.13, 0.80)], [0.01, 0.035, 0.8, 0.8, 0.035, 0.01]),
                                  *FROM_THE_SIDE, lambda p: p[:, 1] > 0.48),
        "rear window": Outline(rounded([(-0.735, -0.440), (-0.725, 0.0), (-0.735, 0.440), (-1.30, 0.468), (-1.90, 0.455), (-1.90, -0.455), (-1.30, -0.468)], [0.05, 2.0, 0.05, 1.5, 0.01, 0.01, 1.5]),
                               *FROM_ABOVE, lambda p: (p[:, 0] < -0.55) & high(p)),
    }
    for outline in result.values():
        outline.line = outline.line + (AHEAD, 0)
    return result


# --- Lines on the skin ----------------------------------------------------------------------------------------------

LAMP = (1.90, 0.700)


def lines(car):
    front, rear = Arch(car.front), Arch(car.rear)
    beside = lambda p: p[:, 1] > 0.78
    ahead = lambda p: p[:, 0] > 1.90
    behind = lambda p: p[:, 0] < -2.05
    above = lambda p: p[:, 2] > 0.50
    return {
        "front arch": Outline(front.line(), *FROM_THE_SIDE, beside),
        "rear arch": Outline(rear.line(), *FROM_THE_SIDE, beside),
        # Below the roof, whose foot goes round outside of it.
        "cockpit": Outline(rounded([(0.80, -0.30), (0.83, 0.0), (0.80, 0.30), (0.62, 0.60), (0.40, 0.640), (-1.00, 0.630), (-1.45, 0.560), (-1.66, 0.42), (-1.70, 0.0), (-1.66, -0.42), (-1.45, -0.560),
                                    (-1.00, -0.630), (0.40, -0.640), (0.62, -0.60)], [0.4, 1.5, 0.4, 0.2, 0.4, 1.0, 0.4, 0.10, 1.5, 0.10, 0.4, 1.0, 0.4, 0.2]), *FROM_ABOVE, lambda p: p[:, 2] > 0.6),
        "bonnet": Outline(rounded([(0.955, -0.62), (0.995, 0.0), (0.955, 0.62), (1.45, 0.560), (1.90, 0.47), (2.06, 0.38), (2.10, 0.0), (2.06, -0.38), (1.90, -0.47), (1.45, -0.560)],
                                  [0.05, 2.0, 0.05, 1.5, 0.6, 0.12, 1.5, 0.12, 0.6, 1.5]), *FROM_ABOVE, above),
        "boot": Outline(rounded([(-1.88, -0.60), (-1.90, 0.0), (-1.88, 0.60), (-2.262, 0.52), (-2.272, 0.0), (-2.262, -0.52)], [0.07, 1.5, 0.07, 0.05, 1.5, 0.05]), *FROM_ABOVE, above),
        "door": Outline(rounded([(0.560, 1.2), (0.600, 0.62), (0.560, 0.285), (-0.465, 0.285), (-0.520, 0.62), (-0.50, 1.2)], [0.01, 0.5, 0.060, 0.070, 0.5, 0.01]), *FROM_THE_SIDE, lambda p: p[:, 1] > 0.66),
        # A low mouth, with a slot above it and a corner opening on either side.
        "mouth": Outline(rounded([(-0.445, 0.168), (0.445, 0.168), (0.520, 0.350), (-0.520, 0.350)], [0.03, 0.03, 0.045, 0.045]), *FROM_AHEAD, ahead),
        "upper slot": Outline(rounded([(-0.400, 0.448), (0.400, 0.448), (0.345, 0.508), (-0.345, 0.508)], [0.014, 0.014, 0.022, 0.022]), *FROM_AHEAD, ahead),
        "corner": Outline(rounded([(0.560, 0.185), (0.735, 0.185), (0.775, 0.330), (0.735, 0.430), (0.620, 0.330)], [0.025, 0.04, 0.04, 0.03, 0.06]), *FROM_AHEAD, ahead),
        "tail panel": Outline(rounded([(-0.735, 0.655), (0.735, 0.655), (0.725, 0.785), (0.0, 0.800), (-0.725, 0.785)], [0.04, 0.04, 0.04, 3.0, 0.04]), *FROM_AHEAD, behind),
        "diffuser": Outline(rounded([(-0.74, 0.10), (0.74, 0.10), (0.68, 0.430), (-0.68, 0.430)], [0.01, 0.01, 0.06, 0.06]), *FROM_AHEAD, behind),
        # The air of the wheels leaves here.
        "tail slot": Outline(rounded([(0.40, 0.500), (0.705, 0.500), (0.720, 0.590), (0.42, 0.590)], 0.024), *FROM_AHEAD, behind),
        "gill": Outline(rounded([(0.800, 0.690), (0.950, 0.715), (0.930, 0.600), (0.900, 0.300), (0.760, 0.300), (0.770, 0.560)], [0.03, 0.02, 0.2, 0.03, 0.04, 0.3]), *FROM_THE_SIDE, lambda p: p[:, 1] > 0.80),
        "scoop": Outline(rounded([(-0.700, 0.735), (-0.660, 0.500), (-0.780, 0.470), (-0.835, 0.640), (-0.830, 0.745)], [0.03, 0.04, 0.04, 0.2, 0.03]), *FROM_THE_SIDE, lambda p: p[:, 1] > 0.80),
        "bonnet vent": Outline(rounded([(1.300, 0.115), (1.330, 0.395), (1.560, 0.350), (1.530, 0.100)], [0.030, 0.035, 0.035, 0.030]), *FROM_ABOVE, above),
        "fender vent": Outline(rounded([(1.255, 0.745), (1.255, 0.890), (1.505, 0.880), (1.505, 0.745)], [0.022, 0.022, 0.022, 0.022]), *FROM_ABOVE, lambda p: p[:, 2] > 0.70),
        "handle": Outline(rounded([(-0.415, 0.700), (-0.265, 0.700), (-0.265, 0.735), (-0.415, 0.735)], 0.0165, 0.003), *FROM_THE_SIDE, lambda p: p[:, 1] > 0.66),
    }


def lamp_line(whole):
    """The headlamp, drawn on the plane that touches the skin there: a slim blade that points to the wheel."""
    top = whole.normals[:, 2] > 0.2
    near = np.where(top, np.hypot(whole.points[:, 0] - LAMP[0], whole.points[:, 1] - LAMP[1]), 9)
    at = np.argmin(near)
    middle, out = whole.points[at], whole.normals[at]
    right = np.array([-0.80, 0.55, 0.0])
    right = surface.unit(right - out * (right @ out))
    up = np.cross(out, right)
    line = rounded([(-0.175, -0.050), (0.05, -0.052), (0.215, -0.012), (0.205, 0.030), (0.02, 0.046), (-0.160, 0.040)], [0.035, 0.8, 0.016, 0.020, 0.9, 0.030])
    return Outline(line, right, up, lambda p: (p[:, 0] > 1.55) & (p[:, 2] > 0.40), middle), (middle, right, up, out)


# --- Panels ---------------------------------------------------------------------------------------------------------

# How deep the walls of each hole go.
WALLS = {"mouth": 0.10, "upper slot": 0.05, "corner": 0.07, "tail panel": 0.014, "diffuser": 0.06, "tail slot": 0.05, "gill": 0.05, "scoop": 0.05, "lamp": 0.045, "cockpit": 0.045, "handle": 0.017,
         "bonnet vent": 0.045, "fender vent": 0.030}
PANELS = ("body", "bonnet", "boot", "door")
# The thickness of the roof with its lining.
THICK = 0.014


def build(car, add, level=4, share=1.0):
    """Adds the skin, the roof and the glass. `add(part, material, mesh, is_mirrored)` takes the left half of what is on both
    sides."""
    whole = skin(car, level)
    ground = surface.Ground(whole)
    outlines = lines(car)
    outlines["lamp"], lamp_frame = lamp_line(whole)
    panels = Panels(whole)
    for name in ("front arch", "rear arch", "cockpit", "mouth", "upper slot", "corner", "lamp", "tail panel", "tail slot", "diffuser", "gill", "scoop", "fender vent", "door", "bonnet", "boot"):
        panels.take("body", name, outlines[name], 0.0 if "arch" in name else SEAM, 0.006 if "arch" in name else 0.0035)
    panels.take("door", "handle", outlines["handle"], 0.0, 0.0025)
    panels.take("bonnet", "bonnet vent", outlines["bonnet vent"], 0.0, 0.0035)
    panels.thin({name: most * share for name, most in {"body": 2600, "bonnet": 660, "boot": 260, "door": 480, "lamp": 46, "tail panel": 90}.items()}, 0.0006)
    for name in PANELS:
        mesh = panels.pieces[name]
        painted(add, mesh)
        for line_name, line in panels.borders(name):
            if line_name == "bottom":
                painted(add, surface.roll(mesh, line, rounded_edge(0.008, 0.03)))
            elif "arch" in line_name:
                painted(add, surface.roll(mesh, line, rounded_edge(0.006, 0.028), down=(0, -1, 0)))
            elif line_name in WALLS:
                radius = {"cockpit": 0.006, "handle": 0.0025}.get(line_name, 0.0035)
                painted(add, surface.roll(mesh, line, rounded_edge(radius)))
                add("body", "dark plastic", surface.roll(mesh, line, [(radius, radius, 90), (radius, WALLS[line_name], 90)]))
            else:
                painted(add, surface.roll(mesh, line, rounded_edge(0.0035)))
                add("body", "dark plastic", surface.roll(mesh, line, [(0.0035, 0.0035, 60), (0.0035 + 0.6 * SEAM, 0.010, 30)]))
    for name, most in (("mouth", 60), ("upper slot", 30), ("corner", 24), ("tail panel", 90), ("tail slot", 24), ("diffuser", 60), ("gill", 30), ("scoop", 24), ("lamp", 40), ("handle", 16), ("bonnet vent", 40), ("fender vent", 30)):
        add("body", "dark plastic", deeper(surface.thin(panels.beyond[name], int(most * share)), WALLS[name] - 0.002))
    behind = panels.beyond["door"]
    behind = clip(behind, 0.05 - outlines["cockpit"].at(behind))
    add("body", "dark plastic", deeper(surface.thin(behind, int(60 * share)), 0.012))
    return panels, ground, lamp_frame, surface.Ground(roof(add, ground, level, share))


# From the car's middle to both edges of the left stripes: a wide one, and a thin one beside it.
STRIPES = ((0.235, 0.375), (0.395, 0.410))


def painted(add, mesh, stripes=STRIPES, lowest=(0.80, 0.50)):
    """The upper side has two stripes on each half, from the mouth over bonnet, roof and boot to the tail's panel. They end
    so high behind and in front."""
    x, y, z = mesh.points[mesh.triangles].mean(axis=1).T
    is_top = z > np.where(x > 0, lowest[1], lowest[0])
    rest = [Mesh(mesh.points, mesh.triangles[~is_top], mesh.normals)]
    top, dark = Mesh(mesh.points, mesh.triangles[is_top], mesh.normals), []
    for low, high in stripes:
        beyond, near = surface.divided(top, top.points[:, 1] - low)
        rest.append(near)
        top, stripe = surface.divided(beyond, beyond.points[:, 1] - high)
        dark.append(stripe)
    rest.append(top)
    for material, parts in (("stripe", dark), ("paint", rest)):
        parts = [part for part in parts if len(part.triangles)]
        if parts:
            add("body", material, joined(parts))


# How many triangles the roof and its windows may have.
ROOF = {"body": 1150, "windscreen": 50, "side window": 18, "quarter window": 14, "rear window": 30}


def roof(add, ground, level, share, whole=None, outlines=None, most=ROOF, painted=painted):
    """Paint round the windows, glass in them, and a lining inside. Returns the whole skin."""
    whole = whole or house(level)
    panels = Panels(whole)
    outlines = outlines or windows()
    for name, outline in outlines.items():
        panels.take("body", name, outline, 0.002, 0.003)
    # What is buried in the body needs no triangles.
    lowest = lambda mesh: clip(mesh, np.array([z - (ground.height(x, y) or 0.0) for x, y, z in mesh.points]) + 0.016)
    for name in panels.pieces:
        panels.pieces[name] = lowest(panels.pieces[name])
    panels.thin({**most, "body": most["body"] * share}, 0.0007)
    mesh = panels.pieces["body"]
    painted(add, mesh)
    add("cabin", "lining", deeper(mesh, THICK).flipped())
    for name, line in panels.borders("body"):
        if name == "bottom":
            continue
        painted(add, surface.roll(mesh, line, rounded_edge(0.003)))
        add("body", "dark plastic", surface.roll(mesh, line, [(0.003, 0.003, 90), (0.003, THICK, 90)]))
        # Back to the lining's edge, for whoever sits inside.
        add("cabin", "lining", surface.roll(mesh, line, [(0.003, THICK, 180), (-0.002, THICK, 180)]))
    for name in outlines:
        add("glass", "glass", deeper(panels.pieces[name], 0.0035))
    return whole
