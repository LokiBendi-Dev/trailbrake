"""The GT3 car's wheels: slicks on rims with one nut, and larger brakes. As in `wheels.py`, the axle is y, and the left
wheel's outside is towards +y."""

import numpy as np

from .shapes import creased, lathe, loft
from .surface import joined

SEGMENTS = 54
RIM = 0.243  # The outer edge of the rim, as a radius.


def tyre(axle):
    """Smooth, with a square shoulder."""
    r, w = axle.radius, 0.5 * axle.width
    high = r - RIM
    side = [(RIM - 0.008, 0.84 * w), (RIM + 0.16 * high, 0.965 * w), (RIM + 0.42 * high, w), (RIM + 0.68 * high, 0.985 * w), (RIM + 0.87 * high, 0.945 * w), (r - 0.0045, 0.885 * w), (r, 0.80 * w)]
    return lathe((side + [(radius, -y) for radius, y in reversed(side)])[::-1], SEGMENTS, 38)


def rim(axle):
    """Ten slim spokes that lie deep in the rim and fork before its edge, round one large nut."""
    w = 0.5 * axle.width
    lip = 0.88 * w
    r = RIM
    parts = [
        lathe([(r, -0.865 * w), (r - 0.004, -0.875 * w), (r - 0.024, -0.80 * w), (r - 0.024, lip - 0.050), (r - 0.017, lip - 0.024), (r - 0.0085, lip - 0.004), (r - 0.004, lip), (r, lip - 0.002), (r + 0.002, lip - 0.012)][::-1], SEGMENTS, 30),
        # The hub, and the nut with its safety pin.
        lathe([(0.0560, lip - 0.0560), (0.0720, lip - 0.0600), (0.0760, lip - 0.0660), (0.0780, lip - 0.110)][::-1], 30, 45),
        creased(lathe([(0.0, lip - 0.0210), (0.0170, lip - 0.0210), (0.0200, lip - 0.0245), (0.0330, lip - 0.0260), (0.0350, lip - 0.0290), (0.0370, lip - 0.0560), (0.0560, lip - 0.0575)][::-1], 12, 30), 28),
    ]
    spokes = []
    for i in range(10):
        middle = 2 * np.pi * i / 10
        for side in (-1, 1):
            rings = []
            # From the hub to the edge: radius, angle from the spoke's middle, half width, front and depth.
            for radius, angle, half, front, deep in ((0.066, 0.052, 0.0062, 0.0600, 0.036), (0.105, 0.036, 0.0056, 0.0540, 0.032), (0.150, 0.034, 0.0050, 0.0470, 0.028), (0.185, 0.060, 0.0050, 0.0380, 0.024), (0.2215, 0.108, 0.0062, 0.0270, 0.020)):
                a = middle + side * angle
                out, along = np.array([np.sin(a), 0, np.cos(a)]), np.array([np.cos(a), 0, -np.sin(a)])
                corner = lambda across, down: out * radius + along * across + np.array([0, lip - front - down, 0])
                rings.append([corner(-half, 0.0035), corner(-0.5 * half, 0.0), corner(0.5 * half, 0.0), corner(half, 0.0035), corner(0.6 * half, deep), corner(-0.6 * half, deep)])
            spokes.append(loft(rings))
    parts.append(creased(joined(spokes), 40))
    return joined(parts)


def disc(axle):
    return joined([
        lathe([(0.118, 0.014), (0.186, 0.014), (0.188, 0.012), (0.188, -0.020)][::-1], 40, 40),
        lathe([(0.055, 0.034), (0.092, 0.034), (0.100, 0.028), (0.102, 0.008), (0.118, 0.014)][::-1], 24, 40),
    ])


def caliper(is_front):
    """Over the disc's rear edge in front, and over its front edge at the rear."""
    rings = []
    for angle in np.linspace(-0.50, 0.50, 11):
        c, s = np.cos(angle), np.sin(angle)
        size = (1 - 0.14 * abs(angle / 0.50) ** 3) * (1 - 0.08 * np.exp(-((angle / 0.06) ** 2)))
        over = 0.206 * (0.55 + 0.45 * size)
        line = [(0.126, 0.020), (0.132, 0.042 * size), (0.190, 0.044 * size), (over, 0.030), (over, -0.034), (0.190, -0.046 * size), (0.132, -0.044 * size), (0.126, -0.026)]
        rings.append([(-c * radius, y, s * radius) for radius, y in line])
    parts = [creased(loft(rings), 40)]
    for angle in (-0.30, 0.0, 0.30):
        parts.append(lathe([(0.0140, 0.0), (0.0140, 0.0445), (0.0118, 0.0460), (0.0, 0.0460)], 12, 40).moved((-0.160 * np.cos(angle), 0, 0.160 * np.sin(angle))))
    mesh = joined(parts)
    return mesh if is_front else mesh.turned([[-1, 0, 0], [0, 1, 0], [0, 0, 1]]).flipped_winding()
