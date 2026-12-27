"""The inside of the touring car: a bare tub that goes on over the rear wheels to the hatch, a roll cage, and the GT3 car's
seat, dashboard, display and switches, which sit further back and higher.

Lengths are in m, x from the centre of mass and z from the ground.
"""

from types import SimpleNamespace

import numpy as np

from . import cabin, gt3_cabin
from .body import deeper
from .dimensions import MOVED
from .shapes import bar, creased, slab
from .surface import Mesh, grid, rounded

# From the GT3 car's driver to this one's.
FROM_GT3 = np.array([MOVED["touring"][0] - MOVED["gt3"][0], 0.0, MOVED["touring"][2] - MOVED["gt3"][2]])
FLOOR = gt3_cabin.FLOOR + FROM_GT3[2]
WALL, BULKHEAD, DECK = 0.740, -1.280, 0.770
TUBE = gt3_cabin.TUBE


def build(car, add, house):
    """Returns the display's markers, as `gt3_cabin.display`."""
    tub(add)
    cage(add, house)

    def moved(by):
        """The same car as the GT3 car's script sees it, and what moves all that it adds."""
        there = SimpleNamespace(**{**vars(car), "moved": tuple(np.array(car.moved) - by), "eyes": np.array(car.eyes) - by, "steering_wheel": np.array(car.steering_wheel) - by})
        return there, lambda part, material, mesh, is_mirrored=True: add(part, material, mesh.moved(by), is_mirrored)

    # The bonnet is higher here, and so is the dashboard behind it.
    higher = FROM_GT3 + (0, 0, 0.030)
    there, put = moved(higher)
    gt3_cabin.dashboard(there, put, 0.722)
    markers = {name: (place + higher, turn) for name, (place, turn) in gt3_cabin.display(there, put).items()}
    there, put = moved(FROM_GT3)
    gt3_cabin.doors(put, WALL)
    gt3_cabin.console(put)
    gt3_cabin.seat(there, put)
    gt3_cabin.extras(put)
    cabin.pedals(lambda part, material, mesh, is_mirrored=True: add(part, material, mesh.moved((car.moved[0], car.moved[1], FLOOR - cabin.FLOOR)), is_mirrored), False)
    return markers


def tub(add):
    middle = (-0.3, 0.0, 0.75)
    front = 0.600
    line = [(BULKHEAD, WALL), (0.14, WALL), (0.42, 0.475), (front, 0.475), (front, 0.0)]
    for (ax, ay), (bx, by) in zip(line, line[1:]):
        top = lambda x: 0.905 if x < 0.2 else 0.880
        wall = gt3_cabin.panel([(ax, ay, top(ax)), (bx, by, top(bx)), (bx, by, FLOOR), (ax, ay, FLOOR)], middle)
        add("cabin", "lining", wall)
        if ax > 0:
            # Its back shows through the windscreen, beside the dashboard.
            add("cabin", "lining", deeper(wall, 0.0003).flipped())
    add("cabin", "lining", gt3_cabin.panel([(BULKHEAD, 0.0, DECK), (BULKHEAD, WALL, DECK), (BULKHEAD, WALL, FLOOR), (BULKHEAD, 0.0, FLOOR)], middle))
    floor = [[(x, y * share, FLOOR) for share in (0.0, 0.5, 1.0)] for x, y in ((BULKHEAD, WALL), (0.14, WALL), (0.42, 0.475), (front, 0.475))]
    add("cabin", "lining", cabin.facing(grid(floor), (0, 0, 2)))
    # Over the rear wheels to the hatch, with walls up to the skin.
    edge = [(BULKHEAD, WALL), (-1.70, 0.720), (-2.05, 0.675), (-2.30, 0.620), (-2.435, 0.540), (-2.435, 0.0)]
    deck = [[(x, y * share, DECK) for share in (0.0, 0.5, 1.0)] for x, y in edge[:-1]]
    add("cabin", "lining", cabin.facing(grid(deck), (0, 0, 2)))
    for (ax, ay), (bx, by) in zip(edge, edge[1:]):
        add("cabin", "lining", gt3_cabin.panel([(ax, ay, 0.910), (bx, by, 0.910), (bx, by, DECK), (ax, ay, DECK)], (-1.7, 0.0, 0.9)))
    # A plain sheet in the rear door.
    y = WALL - 0.004
    sheet = slab(rounded([(-1.24, 0.400), (-0.96, 0.400), (-0.96, 0.850), (-1.24, 0.850)], 0.05, 0.03), 0.0, 0.010, 0.004)
    add("cabin", "dark plastic", creased(Mesh(np.stack([sheet.points[:, 0], y - sheet.points[:, 2], sheet.points[:, 1]], axis=1), sheet.triangles).compacted(), 30))
    # Ribs that stiffen the deck.
    for x in (-1.55, -1.80, -2.05):
        add("cabin", "lining", bar([(x, 0.0, DECK), (x, 0.60, DECK)], 0.010, 6))


def cage(add, house):
    """As the GT3 car's: a hoop behind the driver with a cross in it, bars along the pillars, stays to the back, and a cross in
    each front door."""
    under = lambda x, y, by=0.050: np.array([x, y, house.height(x, y) - by])
    hoop = -0.900
    corner = under(hoop, 0.540, 0.054)
    side = [(hoop, 0.690, FLOOR), (hoop, 0.690, 0.80), (hoop, 0.655, 0.960), (hoop, 0.600, 1.090), corner]
    over = [corner, under(hoop, 0.40), under(hoop, 0.18), under(hoop, 0.0)]
    add("cabin", "steel", bar(side, TUBE, 8, 9))
    add("cabin", "steel", bar([*over, *[p * (1, -1, 1) for p in over[-2::-1]]], TUBE, 8), False)
    front = [corner, under(-0.70, 0.547, 0.054), under(-0.42, 0.552, 0.054), under(-0.25, 0.573, 0.047), under(-0.09, 0.605, 0.044), under(0.06, 0.630, 0.044), under(0.24, 0.655), (0.300, 0.664, 0.790), (0.300, 0.680, FLOOR)]
    add("cabin", "steel", bar(front, 0.0145, 8))
    add("cabin", "steel", bar([under(-0.330, 0.555, 0.053), under(-0.330, 0.25, 0.044), under(-0.330, 0.0, 0.044)], 0.0150, 8))
    add("cabin", "steel", bar([corner, (-2.050, 0.480, DECK)], TUBE, 8))
    add("cabin", "steel", bar([corner * (1, -1, 1), (hoop - 0.02, 0.670, 0.52)], 0.0165, 8), False)
    add("cabin", "steel", bar([(hoop, 0.683, 0.660), (hoop, -0.683, 0.660)], 0.0165, 8), False)
    add("cabin", "steel", bar([(-1.95, 0.470, 0.815), under(hoop - 0.03, -0.30, 0.057)], 0.0150, 8), False)
    y = 0.697
    for a, b in (((hoop, y, 0.360), (0.290, y, 0.630)), ((hoop, y, 0.670), (0.290, y, 0.360))):
        add("cabin", "steel", bar([a, b], 0.0165, 8))
