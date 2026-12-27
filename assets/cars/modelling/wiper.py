"""The one wiper of a car with a roof. It rests along the lower edge of the windscreen."""

import numpy as np

from .shapes import aimed, bar, dome, lathe, loft, ring
from .surface import joined, unit


def build(parts, ground, pivot, reach, up=0.035, half=0.27):
    """Turns on a pivot at this place (x, y) of the cowl. The middle of its blade is at y = `reach`, so far `up` from the
    glass's lower edge, and the blade goes `half` its length to either side."""
    from .fit import tree_of

    glass, down = tree_of(joined([mesh for _, mesh in parts.meshes["glass"]])), (0, 0, -1)

    def on(x, y, high):
        """What is so high above the glass itself, which is flatter than the skin that it was cut from."""
        place, normal, _, _ = glass.ray_cast((float(x), float(y), 3.0), down)
        return np.array(place) + high * unit(np.array(normal) * np.sign(normal[2]))

    def edge(y):
        """How far ahead the glass can be seen."""
        for x in np.arange(1.2, 0.2, -0.002):
            place = glass.ray_cast((float(x), float(y), 3.0), down)[0]
            if place is not None and place[2] > ground.height(x, y):
                return x

    def beam(middles, ups, wide, high, sides=6):
        """A bar with an oval section, so wide along the surface and so high from it, in half lengths."""
        middles = np.array(middles)
        ways = unit(np.gradient(middles, axis=0))
        return loft([ring(p, w * unit(np.cross(u, way)), h * unit(u), 3, sides) for p, u, way, w, h in zip(middles, ups, ways, wide, high)])

    foot, out = ground.facing(*np.abs(pivot))
    foot, out = foot * (1, np.sign(pivot[1]), 1), out * (1, np.sign(pivot[1]), 1)
    # A sleeve that comes out of the cowl, the arm's head round it, and a nut with a round cap.
    parts.add("body", "dark plastic", aimed(lathe([(0.0175, -0.0020), (0.0150, 0.0060), (0.0135, 0.0085), (0.0135, 0.0215), (0.0, 0.0225)], 14, 30), foot, out), False)
    parts.add("body", "steel", aimed(dome(0.0085, 0.0070, 10, 3), foot + 0.0215 * out, out), False)

    # The blade follows the glass: a lip of rubber on it, and a spine that holds the lip.
    across = np.linspace(reach - half, reach + half, 9)
    ahead = np.array([edge(y) for y in across]) - up
    # Without the small steps with which the edge was found.
    ahead = np.polyval(np.polyfit(across, ahead, 4), across)
    normals = [unit(on(x, y, 1.0) - on(x, y, 0.0)) for x, y in zip(ahead, across)]
    thin = np.array([0.6, 1, 1, 1, 1, 1, 1, 1, 0.6])
    parts.add("body", "dark plastic", beam([on(x, y, 0.0040) for x, y in zip(ahead, across)], normals, 0.0016 * thin, 0.0046 * thin**0, 4), False)
    parts.add("body", "dark plastic", beam([on(x, y, 0.0095) for x, y in zip(ahead, across)], normals, 0.0050 * thin, 0.0030 * thin), False)

    # The arm, from the pivot over the glass's edge to the joint on the spine.
    middle = len(across) // 2
    joint, above = on(ahead[middle], across[middle], 0.0165), normals[middle]
    start = foot + 0.0150 * out
    share = np.array([0.0, 0.10, 0.30, 0.60, 0.94, 1.03])
    places = start + share[:, None] * (joint - start)
    # A little bent, so that it stays clear of the edge below it.
    places += (0.006 * np.sin(np.pi * np.clip(share, 0, 1)))[:, None] * out
    ups = unit(out + share[:, None] * (above - out))
    parts.add("body", "dark plastic", beam(places, ups, [0.0100, 0.0085, 0.0070, 0.0060, 0.0050, 0.0040], [0.0060, 0.0050, 0.0040, 0.0035, 0.0032, 0.0028]), False)
    # A pin through the arm's end, on a saddle that stands on the spine.
    along = unit(on(ahead[middle + 1], across[middle + 1], 0) - on(ahead[middle - 1], across[middle - 1], 0))
    side = unit(np.cross(above, along))
    parts.add("body", "dark plastic", beam([joint - 0.0050 * above - s * along for s in (-0.020, 0.0, 0.020)], [above] * 3, [0.0045, 0.0068, 0.0045], [0.0018, 0.0060, 0.0018]), False)
    parts.add("body", "steel", bar([joint - 0.0085 * side, joint + 0.0085 * side], 0.0030, 6), False)
