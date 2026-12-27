"""The inside of the GT3 car: a bare tub with a roll cage, one seat, a dashboard with a display, switches, and a steering wheel
with buttons.

The driver, their seat, the pedals and the wheel are the roadster's, moved by `car.moved`. Lengths are in m, x from the
centre of mass and z from the ground.
"""

import numpy as np

from . import cabin, seats, soft, surface
from .dimensions import SEAT
from .fittings import facing as looking
from .shapes import aimed, bar, bezel, bolt, creased, dome, lathe, loft, ring, slab, thread
from .steering import GRIPS, lean
from .surface import Mesh, grid, joined, rounded, smooth, unit

FLOOR = 0.1305
WALL = 0.655  # How far the inner sides of the doors are from the middle.
BULKHEAD = -0.98


def build(car, add, house):
    tub(add)
    doors(add)
    dashboard(car, add)
    display(car, add)
    console(add)
    cage(add, house)
    # The driver's seat is lower than the floor allows the pedals to be.
    cabin.pedals(lambda part, material, mesh, is_mirrored=True: add(part, material, mesh.moved((car.moved[0], car.moved[1], FLOOR - cabin.FLOOR)), is_mirrored), False)
    seat(car, add)
    extras(add)


def panel(corners, to, across=1, down=1):
    """A flat sheet with four corners in turn, seen from the place `to`."""
    a, b, c, d = np.asarray(corners, float)
    rows = [[(1 - v) * ((1 - u) * a + u * b) + v * ((1 - u) * d + u * c) for u in np.linspace(0, 1, across + 1)] for v in np.linspace(0, 1, down + 1)]
    return cabin.facing(grid(rows), to)


def tub(add):
    middle = (0.0, 0.0, 0.7)
    front, w, rear = 0.93, WALL, BULKHEAD
    # Beside the legs the wheels need room, so the tub gets narrow there.
    line = [(rear, 0.0), (rear, 0.600), (-0.84, w), (0.55, w), (0.78, 0.475), (front, 0.475), (front, 0.0)]
    for (ax, ay), (bx, by) in zip(line, line[1:]):
        top = lambda x: 0.829 if x < -0.9 else 0.845 if x < 0.56 else 0.800
        add("cabin", "lining", panel([(ax, ay, top(ax)), (bx, by, top(bx)), (bx, by, FLOOR), (ax, ay, FLOOR)], middle))
    floor = [[(x, y * share, FLOOR) for share in (0.0, 0.5, 1.0)] for x, y in ((rear, 0.600), (-0.84, w), (0.55, w), (0.78, 0.475), (front, 0.475))]
    add("cabin", "lining", cabin.facing(grid(floor), (0, 0, 2)))
    # Behind the seat, the wall leans back to a shelf below the rear window. The shelf ends at the boot.
    # It ends below the skin, or else one looks past it into the body through the side windows.
    shelf = [[(rear, y, 0.829) for y in (0.0, 0.30, 0.665)], [(-1.45, y, 0.834) for y in (0.0, 0.30, 0.600)], [(-1.73, y, 0.834) for y in (0.0, 0.22, 0.45)]]
    beside = [[(-0.80, WALL, 0.829), (rear, 0.600, 0.829)], [(-0.80, 0.668, 0.829), (rear, 0.668, 0.829)]]
    for part in (shelf, beside):
        add("cabin", "lining", cabin.facing(grid(part), (0, 0, 2)))


def doors(add, wall=WALL):
    """A thin sheet with a raised frame, a loop to close the door, and a lever to open it."""
    y = wall - 0.004
    line = rounded([(-0.43, 0.330), (0.47, 0.330), (0.47, 0.770), (-0.43, 0.790)], 0.07, 0.03)
    sheet = slab(line, 0.0, 0.010, 0.004)
    # From (along, up, thick) to the car: it is thick towards the middle.
    add("cabin", "dark plastic", creased(Mesh(np.stack([sheet.points[:, 0], y - sheet.points[:, 2], sheet.points[:, 1]], axis=1), sheet.triangles).compacted(), 30))
    add("cabin", "belt", bar([(0.10, y - 0.012, 0.690), (0.13, y - 0.040, 0.675), (0.20, y - 0.045, 0.672), (0.26, y - 0.040, 0.678), (0.29, y - 0.012, 0.695)], 0.0075, 6, 8))
    add("cabin", "alloy", bar([(0.38, y - 0.010, 0.700), (0.375, y - 0.028, 0.700), (0.31, y - 0.030, 0.695)], [0.007, 0.006, 0.005], 7))


# --- Dashboard ------------------------------------------------------------------------------------------------------

# Its near edge from the top down, from the edge's place: ahead, and up from the ground.
LIP = [(0.060, 0.7560), (0.025, 0.7500), (0.008, 0.7400), (0.000, 0.7260), (0.003, 0.7120), (0.016, 0.7000), (0.030, 0.6300), (0.050, 0.6120), (0.110, 0.6000), (0.420, 0.5900)]


def near_edge(y):
    """It is a little nearer to the driver before them, and further away at the doors."""
    return 0.392 + 0.030 * smooth((np.abs(y) - 0.45) / 0.20)


def dashboard(car, add, half=0.648):
    # The windscreen's foot, less what keeps the edge below the glass.
    ahead = lambda y: 0.850 - 0.125 * (np.abs(y) / 0.6) ** 2.2
    ys = half * np.sin(np.linspace(-0.5 * np.pi, 0.5 * np.pi, 25))
    rows = []
    for y in ys:
        back = near_edge(y)
        far = ahead(y)
        top = [(far, 0.826), (0.5 * (far + back + 0.12), 0.800), (back + 0.12, 0.768)]
        rows.append([(x, y, z) for x, z in top] + [(back + x, y, z) for x, z in LIP])
    # Dull, or it would show in the windscreen.
    add("cabin", "lining", looking(grid(rows), (-0.3, 0, 1)), False)
    seam = [(near_edge(y) + 0.0085, y, 0.7415) for y in np.linspace(-0.62, 0.62, 31)]
    add("cabin", "thread", thread([(x - 0.001, y, z + 0.001) for x, y, z in seam], (-0.6, 0, 0.8), 0.0022), False)
    # Two hoses for air, one to the driver and one to the windscreen.
    for y in (0.590, 0.105, -0.420):
        place, way = np.array([near_edge(y) + 0.020, y, 0.664]), unit(np.array([-1.0, 0, 0.16]))
        add("cabin", "alloy", aimed(bezel(0.027, 0.0040, 0.0060, 22), place, way), False)
        add("cabin", "instrument", aimed(lathe([(0.027, 0.0035), (0.027, 0.0008), (0.0, 0.0008)], 22, 40), place, way), False)
        for up in (-0.4, 0.4):
            half = 0.026 * np.sqrt(1 - up * up)
            add("cabin", "dark plastic", bar([place + way * 0.003 + (0, s * half, up * 0.027) for s in (-1, 1)], 0.0016, 4), False)
    # The column.
    axis, middle = lean() @ np.array([1.0, 0, 0]), np.array(car.steering_wheel)
    add("cabin", "alloy", bar([middle + axis * 0.03, middle + axis * 0.30], 0.021, 14), False)
    add("cabin", "dark plastic", creased(loft([ring(middle + axis * far, (0, half, 0), lean() @ np.array([0, 0, high]), 3, 14) for far, half, high in ((0.110, 0.036, 0.034), (0.118, 0.042, 0.040), (0.260, 0.046, 0.044))]), 50), False)


def display(car, add):
    """A box with one screen: a row of lamps for the shift, a bar for the engine's speed, and fields. They have no numbers,
    since the game shows those itself."""
    place = np.array([0.395, SEAT, 0.808]) + (0, car.moved[1], 0)
    out = unit(np.array(car.eyes) - place)
    side = unit(np.cross((0, 0, 1), out))
    up = np.cross(out, side)
    turn = np.stack([side, up, out], axis=1)
    at = lambda mesh, high=0.0: mesh.turned(turn).moved(place + high * out)
    box = rounded([(-0.105, -0.058), (0.105, -0.058), (0.105, 0.058), (-0.105, 0.058)], 0.010, 0.006)
    add("cabin", "dark plastic", at(creased(slab(box, -0.030, 0.004, 0.0025), 30)), False)
    add("cabin", "instrument", at(creased(slab(rounded([(-0.094, -0.049), (0.094, -0.049), (0.094, 0.034), (-0.094, 0.034)], 0.004, 0.01), 0.003, 0.0052, 0.0006), 30)), False)
    # Its foot.
    add("cabin", "dark plastic", loft([ring(place - 0.02 * out + (ahead, 0, z), (0.012, 0, 0), (0, 0.045, 0), 4, 8) for ahead, z in ((0.0, -0.045), (0.020, -0.075))]), False)

    def field(material, low, high, bottom, top, over=0.0055):
        corners = [(low, bottom, over), (high, bottom, over), (high, top, over), (low, top, over)]
        add("cabin", material, at(Mesh(corners, [(0, 1, 2), (0, 2, 3)])), False)

    for i in range(10):
        lamp = dome(0.0040, 0.0025, 8, 2).turned([[1, 0, 0], [0, 0, 1], [0, 1, 0]]).flipped_winding()
        # From the outer ends to the middle, all of them dark but the outer two.
        add("cabin", "marking" if i in (0, 9) else "steel", at(lamp.moved((-0.0765 + 0.017 * i, 0.0450, 0.004))), False)
    # The driver's left is +y, and so is `side`'s other end.
    for i in range(16):
        low = 0.086 - 0.0108 * i
        field("belt" if i > 13 else "marking", low - 0.0090, low, 0.0185, 0.0285)
    field("marking", -0.014, 0.014, -0.026, 0.010)
    field("instrument", -0.0105, 0.0105, -0.0225, 0.0065, 0.0065)
    for low, high, bottom, top, material in ((0.034, 0.084, 0.000, 0.010, "marking"), (0.034, 0.066, -0.016, -0.007, "mark"), (0.034, 0.075, -0.031, -0.022, "marking"),
                                             (-0.084, -0.034, 0.000, 0.010, "marking"), (-0.084, -0.050, -0.016, -0.007, "belt"), (-0.084, -0.042, -0.031, -0.022, "marking"), (-0.084, 0.084, -0.044, -0.0415, "mark")):
        field(material, low, high, bottom, top)


def console(add):
    """The tunnel with a box of switches on it, in reach of the driver."""
    top = lambda x: np.interp(x, [-0.95, -0.40, 0.10, 0.45, 0.80], [0.300, 0.300, 0.330, 0.400, 0.440])
    hump = []
    for x in (-0.97, -0.50, 0.0, 0.25, 0.45, 0.90):
        high = top(x)
        hump.append(ring((x, 0, 0.5 * (high + FLOOR - 0.02)), (0, 0.095, 0), (0, 0, 0.5 * (high - FLOOR + 0.02)), 5, 16))
    add("cabin", "lining", creased(loft(hump), 50), False)
    # The box leans towards the driver's eye.
    low, high = np.array([0.100, 0.0, 0.395]), np.array([0.365, 0.0, 0.600])
    way = unit(high - low)
    out = unit(np.cross(way, (0, 1, 0)))
    out = out if out[2] > 0 else -out
    side = np.array([0, 1.0, 0])
    turn = np.stack([way, side, np.cross(way, side)], axis=1)
    turn[:, 2] *= np.sign(turn[:, 2] @ out)
    size = np.linalg.norm(high - low)
    plate = slab(rounded([(0, -0.082), (size, -0.082), (size, 0.082), (0, 0.082)], 0.012, 0.01), -0.050, 0.0, 0.004)
    if np.linalg.det(turn) < 0:
        plate = Mesh(plate.points, plate.triangles[:, ::-1], plate.normals)
    add("cabin", "dark plastic", creased(plate.turned(turn).moved(low), 30), False)
    for x, y in ((0.13, 0.0), (0.30, 0.0)):
        add("cabin", "steel", bar([(x, y - 0.05, 0.30), (x, y - 0.05, 0.40)], 0.010, 6), False)
    put = lambda mesh, along, across: aimed(mesh, low + way * along + side * across + out * 0.0002, out)
    # Rows of switches with a guard, turning knobs, and buttons that light up.
    for along in (0.045, 0.095):
        for i in range(5):
            across = -0.060 + 0.030 * i
            add("cabin", "steel", put(bolt(0.0062, 0.0030), along, across), False)
            foot = low + way * along + side * across + out * 0.002
            tip = foot + out * 0.017 + way * (0.005 if (i + int(along * 100)) % 3 else -0.005)
            add("cabin", "alloy", bar([foot, tip], [0.0020, 0.0032], 6), False)
    for along in (0.150, 0.195):
        for i, material in enumerate(("marking", "mark", "belt", "marking", "suit") if along < 0.17 else ("suit", "marking", "mark", "suit", "belt")):
            across = -0.060 + 0.030 * i
            add("cabin", "dark plastic", put(bezel(0.0085, 0.0028, 0.0040, 12), along, across), False)
            add("cabin", material, put(dome(0.0085, 0.0035, 12, 2), along, across), False)
    for i, across in enumerate((-0.052, 0.0, 0.052)):
        knob = lathe([(0.0165, 0.0), (0.0160, 0.004), (0.0125, 0.006), (0.0115, 0.018), (0.0100, 0.020), (0.0, 0.020)], 16, 40)
        add("cabin", "alloy" if i == 1 else "dark plastic", put(knob, 0.255, across), False)
        line = low + way * (0.255 + 0.006) + side * across + out * 0.0206
        add("cabin", "marking", Mesh(*strip(line, way, side, out, 0.0045, 0.0009)), False)


def strip(middle, way, side, out, half, wide):
    """A thin mark that looks along `out`."""
    corners = [middle - half * way - wide * side, middle + half * way - wide * side, middle + half * way + wide * side, middle - half * way + wide * side]
    normal = np.cross(corners[1] - corners[0], corners[2] - corners[0])
    return corners, [(0, 1, 2), (0, 2, 3)] if normal @ out > 0 else [(0, 2, 1), (0, 3, 2)]


# --- Cage and seat --------------------------------------------------------------------------------------------------

TUBE = 0.0195


def cage(add, house):
    """Bars along the pillars and the roof, a hoop behind the driver with a cross in it, stays to the back, and a cross in each
    door."""
    # So far below the outer skin that the lining isn't touched.
    under = lambda x, y, by=0.050: np.array([x, y, house.height(x, y) - by])
    hoop = -0.560
    corner = under(hoop, 0.500, 0.052)
    side = [(hoop, 0.605, FLOOR), (hoop, 0.605, 0.72), (hoop, 0.580, 0.90), (hoop, 0.550, 1.020), corner]
    over = [corner, under(hoop, 0.38), under(hoop, 0.18), under(hoop, 0.0)]
    smooth_bar = lambda path, pieces, radius=TUBE: add("cabin", "steel", bar(path, radius, 8, pieces))
    smooth_bar(side, 9)
    add("cabin", "steel", bar([*over, *[p * (1, -1, 1) for p in over[-2::-1]]], TUBE, 8), False)
    # Over the doors, and down the pillar beside the windscreen. The bar over it is thinner, so that its ends are inside.
    front = [corner, under(-0.35, 0.512, 0.052), under(-0.10, 0.514, 0.052), under(0.08, 0.518), under(0.24, 0.532), under(0.44, 0.562), under(0.62, 0.592), (0.690, 0.600, 0.70), (0.690, 0.615, FLOOR)]
    add("cabin", "steel", bar(front, 0.0165, 8))
    add("cabin", "steel", bar([under(0.030, 0.516, 0.051), under(0.030, 0.25, 0.044), under(0.030, 0.0, 0.044)], 0.0150, 8))
    # Stays, and the crosses.
    add("cabin", "steel", bar([corner, (-1.42, 0.420, 0.840)], TUBE, 8))
    add("cabin", "steel", bar([corner * (1, -1, 1), (hoop - 0.02, 0.590, 0.50)], 0.0165, 8), False)
    add("cabin", "steel", bar([(hoop, 0.598, 0.62), (hoop, -0.598, 0.62)], 0.0165, 8), False)
    add("cabin", "steel", bar([(-1.30, 0.41, 0.880), under(hoop - 0.03, -0.30, 0.055)], 0.0150, 8), False)
    y = 0.612
    for a, b in (((hoop, y, 0.300), (0.665, y, 0.560)), ((hoop, y, 0.600), (0.665, y, 0.290))):
        add("cabin", "steel", bar([a, b], 0.0165, 8))


def seat(car, add):
    """The roadster's seat without its passenger's, higher at the shoulders, and with two wings beside the helmet."""
    move = np.array(car.moved) + (0, SEAT, 0)
    shell = seats.solid()
    parts = [shell]
    for side in (-1, 1):
        parts.append(soft.capsule((-0.505, 0.150 * side, 0.830), (-0.500, 0.165 * side, 0.955), 0.036, 0.034))
        parts.append(soft.melted([soft.capsule((-0.500, 0.165 * side, 0.955), (-0.385, 0.180 * side, 0.985), 0.034, 0.024), soft.capsule((-0.505, 0.150 * side, 0.850), (-0.390, 0.178 * side, 0.955), 0.030, 0.024)], 0.03))
    parts.append(soft.block((-0.545, 0, 0.930), (0.080, 0.150, 0.034), 0.030, soft.leaning(0.5 * np.pi + 0.29)))
    whole = soft.melted(parts, 0.045)
    dense = soft.skin(whole, (-0.70, -0.29, 0.14), (0.27, 0.29, 1.08), 0.010)
    add("cabin", "dark plastic", surface.thin(dense, 1500, is_skin=False).moved(move), False)
    pads = []
    for low, high, half in ((0.375, 0.500, 0.130), (0.515, 0.640, 0.134), (0.655, 0.760, 0.132)):
        line = rounded([(-half, low), (half, low), (half, high), (-half, high)], 0.022, 0.006)
        pads.append(seats.pad(dense, surface.Outline(line, *surface.FROM_AHEAD, lambda p: (p[:, 0] > -0.50) & (p[:, 2] > 0.34))))
    for back, ahead in ((-0.200, -0.070), (-0.055, 0.075)):
        line = rounded([(back, -0.130), (ahead, -0.130), (ahead, 0.130), (back, 0.130)], 0.022, 0.006)
        pads.append(seats.pad(dense, surface.Outline(line, *surface.FROM_ABOVE, lambda p: (p[:, 2] > 0.26) & (p[:, 2] < 0.45))))
    for side in (-1, 1):
        line = rounded([(-0.480, 0.905), (-0.375, 0.925), (-0.375, 1.000), (-0.480, 0.985)], 0.02, 0.006)
        inner = surface.Outline(line, *surface.FROM_THE_SIDE, lambda p, side=side: p[:, 1] * side > 0.10)
        facing = np.where(dense.normals[:, 1] * side < -0.3, -inner.at(dense), -9.0)
        piece = surface.thin(surface.clip(dense, facing), 22, 0.0025)
        pads.append(Mesh(piece.points + 0.004 * piece.normals, piece.triangles, piece.normals))
    add("cabin", "cloth", joined(pads).moved(move), False)
    # Rails below it, and the ends of the belts, which go over a bar of the cage.
    for y in (-0.15, 0.15):
        add("cabin", "alloy", bar([(-0.42, y + move[1], FLOOR + 0.012), (0.02, y + move[1], FLOOR + 0.012)], 0.012, 6), False)


def extras(add):
    """Beside the driver, where the passenger would be: an extinguisher, a box for the electronics, and the driver's bottle."""
    tank = lathe([(0.0, -0.195), (0.040, -0.192), (0.060, -0.175), (0.062, -0.165), (0.062, 0.150), (0.055, 0.175), (0.026, 0.192), (0.022, 0.215), (0.0, 0.216)], 20, 50)
    place = np.array([0.050, -0.375, FLOOR + 0.080])
    add("cabin", "belt", aimed(tank, place, (0, -1, 0)), False)
    for y in (-0.10, 0.10):
        add("cabin", "alloy", aimed(lathe([(0.0632, -0.012), (0.0640, -0.012), (0.0640, 0.012), (0.0632, 0.012)], 20, 30), place + (0, y, 0), (0, -1, 0)), False)
    box = creased(slab(rounded([(-0.14, -0.16), (0.14, -0.16), (0.14, 0.16), (-0.14, 0.16)], 0.015, 0.01), 0.0, 0.085, 0.004), 30)
    add("cabin", "instrument", box.moved((-0.400, -0.370, FLOOR)), False)
    for y in np.linspace(-0.12, 0.12, 7):
        add("cabin", "alloy", bar([(-0.52, y - 0.370, FLOOR + 0.0855), (-0.28, y - 0.370, FLOOR + 0.0855)], 0.0040, 4), False)
    cable = [(-0.26, -0.30, FLOOR + 0.05), (-0.10, -0.22, FLOOR + 0.03), (0.20, -0.17, FLOOR + 0.03), (0.50, -0.20, FLOOR + 0.12), (0.62, -0.22, 0.52)]
    add("cabin", "leather", bar(cable, 0.009, 6, 12), False)


# --- The steering wheel ---------------------------------------------------------------------------------------------


def steering_wheel(add):
    """In its own axes, as in `steering.py`: it turns about x, which goes away from the driver, and its top is at z. The hands
    hold it where the roadster's rim is, but above and below it is flat, so that one sees the display over it."""
    add = (lambda put: lambda material, mesh: put("steering_wheel", material, mesh, False))(add)
    around, sides, radius = 56, 10, 0.165
    turn = np.linspace(0, 2 * np.pi, around, endpoint=False)
    path = radius * np.stack([np.zeros(around), np.sin(turn), np.cos(turn)], axis=1)
    for sign, flat in ((1, 0.112), (-1, 0.118)):
        far = flat - sign * path[:, 2]
        path[:, 2] = sign * (flat - 0.5 * (far + np.sqrt(far**2 + 0.014**2)))
    way = unit(np.roll(path, -1, axis=0) - np.roll(path, 1, axis=0))
    out = np.cross(way, [1.0, 0, 0])
    from_top = np.abs((turn + np.pi) % (2 * np.pi) - np.pi)
    grip = smooth(np.minimum(from_top - GRIPS[0], GRIPS[1] - from_top) / 0.12)
    rows = [ring(place, (0.0145 + 0.0030 * g, 0, 0), away * (0.0125 + 0.0030 * g), 2.4, sides) for place, away, g in zip(path, out, grip)]
    rim = grid([*rows, rows[0]], closed=True)
    middle = np.repeat(path, sides, axis=0)
    rim = rim if np.sum(rim.normals[: around * sides] * (rim.points[: around * sides] - middle)) > 0 else rim.flipped()
    # The joint of its two ends has one normal again.
    rim.normals[-sides:] = rim.normals[:sides] = unit(rim.normals[-sides:] + rim.normals[:sides])
    add("leather", rim)
    seam = path - out * 0.0118 - np.array([1.0, 0, 0]) * 0.0075
    add("thread", thread(seam, -0.8 * out - np.array([0.55, 0, 0]), 0.0016, True))
    # A plate from grip to grip, seen by the driver as y to the left and z up.
    upright = np.array([[0, 0, -1.0], [-1.0, 0, 0], [0, 1.0, 0]])  # (right, up, to the driver) to the wheel's axes
    on = lambda mesh, high=0.0: mesh.turned(upright).moved((-high, 0, 0))
    line = rounded([(-0.158, -0.022), (-0.100, -0.075), (0.100, -0.075), (0.158, -0.022), (0.158, 0.030), (0.098, 0.062), (-0.098, 0.062), (-0.158, 0.030)], [0.01, 0.04, 0.04, 0.01, 0.01, 0.03, 0.03, 0.01], 0.012)
    add("dark plastic", on(creased(slab(line, -0.004, 0.006, 0.002), 30)))
    add("alloy", aimed(lathe([(0.0, -0.19), (0.021, -0.19), (0.021, -0.045), (0.036, -0.040), (0.036, -0.004)], 20, 40), (0, 0, 0), (-1, 0, 0)))
    add("steel", aimed(lathe([(0.0300, 0.006), (0.0300, 0.012), (0.0270, 0.015), (0.0, 0.0155)], 20, 40), (0, 0, 0), (-1, 0, 0)))
    put = lambda mesh, right, up: aimed(mesh, (-0.006, -right, up), (-1, 0, 0))
    for right, up, material in ((-0.122, 0.022, "belt"), (-0.086, 0.040, "marking"), (-0.050, 0.046, "suit"), (0.050, 0.046, "mark"), (0.086, 0.040, "marking"), (0.122, 0.022, "belt"),
                                (-0.122, -0.012, "mark"), (0.122, -0.012, "suit")):
        add("alloy", put(bezel(0.0082, 0.0024, 0.0045, 10), right, up))
        add(material, put(dome(0.0082, 0.0040, 10, 2), right, up))
    for right, up in ((-0.074, -0.004), (0.074, -0.004), (-0.050, -0.048), (0.0, -0.052), (0.050, -0.048)):
        add("dark plastic", put(lathe([(0.0135, 0.0), (0.0130, 0.004), (0.0098, 0.0055), (0.0090, 0.0150), (0.0, 0.0160)], 10, 40), right, up))
        add("marking", Mesh(*strip(np.array([-0.0226, -right, up + 0.0045]), np.array([0, 0, 1.0]), np.array([0, 1.0, 0]), np.array([-1.0, 0, 0]), 0.0040, 0.0009)))
    # Levers for the gears behind it.
    for side in (-1, 1):
        lever = rounded([(0.045, 0.010), (0.120, 0.016), (0.150, 0.040), (0.148, 0.062), (0.120, 0.058), (0.045, 0.034)], [0.004, 0.03, 0.02, 0.01, 0.03, 0.004], 0.012)
        lever = lever * (side, 1)
        add("steel", on(creased(slab(lever, 0.0, 0.003, 0.001), 30), -0.028))
    # What marks the top while it turns.
    add("mark", on(creased(slab(np.array([(-0.016, 0.1045), (0.016, 0.1045), (0.016, 0.1195), (-0.016, 0.1195)]), 0.0125, 0.0152, 0.0010), 30)))
