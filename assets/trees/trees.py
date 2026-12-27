#!/usr/bin/env python3
"""Makes the trees: the two sheets that `tools/images/pack` packs, and the file of shapes. `tools/trees/build` runs it.

    assets/trees/trees.py SCANS_FOLDER OUT_FOLDER SHAPES_FILE
"""

import concurrent.futures
import math
import os
import struct
import sys

# Each process has a processor of its own, so more threads would only be in each other's way.
os.environ["OPENBLAS_NUM_THREADS"] = "1"

import numpy as np  # noqa: E402

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import shapes  # noqa: E402
import sheets  # noqa: E402

VERSION = 1
# Of a picture for the distance, in pixels, and how many times as many it is drawn with along each side.
WIDTH, HEIGHT, FINER = 512, 1024, 2
# Trunks and limbs are drawn thicker there by so many m to each side.
BARK_WIDER = 0.10


def drawn(shape, sheet, half, tall):
    """The shape from one side, with y to the left: colours times how open each place is. No sun."""
    corners, triangles = shape
    width, height = WIDTH * FINER, HEIGHT * FINER
    x = (0.5 - corners[:, 1] / (2 * half)) * width
    y = (1 - corners[:, 2] / tall) * height
    depth = np.full((height, width), -1e9)
    out = np.zeros((height, width, 4), np.float32)
    side = sheet.shape[0]
    for a, b, c in triangles:
        area = (x[b] - x[a]) * (y[c] - y[a]) - (x[c] - x[a]) * (y[b] - y[a])
        if abs(area) < 0.01:
            continue
        x0, x1 = max(0, int(min(x[a], x[b], x[c]))), min(width, int(max(x[a], x[b], x[c])) + 2)
        y0, y1 = max(0, int(min(y[a], y[b], y[c]))), min(height, int(max(y[a], y[b], y[c])) + 2)
        if x0 >= x1 or y0 >= y1:
            continue
        down, right = np.mgrid[y0:y1, x0:x1] + 0.5
        u = ((x[b] - right) * (y[c] - down) - (x[c] - right) * (y[b] - down)) / area
        v = ((x[c] - right) * (y[a] - down) - (x[a] - right) * (y[c] - down)) / area
        inside = (u >= 0) & (v >= 0) & (u + v <= 1)
        if not inside.any():
            continue
        weights = np.stack([u[inside], v[inside], 1 - u[inside] - v[inside]], 1)
        mixed = weights @ corners[[a, b, c]]
        column = np.clip((mixed[:, 6] * side).astype(int), 0, side - 1)
        row = np.clip((mixed[:, 7] * side).astype(int), 0, side - 1)
        seen = sheet[row, column]
        places = np.argwhere(inside) + [y0, x0]
        good = (seen[:, 3] >= 0.5) & (mixed[:, 0] > depth[places[:, 0], places[:, 1]])
        places, seen, mixed = places[good], seen[good], mixed[good]
        depth[places[:, 0], places[:, 1]] = mixed[:, 0]
        # What the sky doesn't reach is dark, though not as dark as in the picture's full light.
        shade = (0.45 + 0.55 * mixed[:, 11:12]) / sheets.MEAN
        out[places[:, 0], places[:, 1]] = np.concatenate([seen[:, :3] * mixed[:, 8:11] * shade, np.ones((len(seen), 1))], 1)
    small = out.reshape(HEIGHT, FINER, WIDTH, FINER, 4).mean((1, 3))
    return small


def far(kind, number, half, tall, colour):
    """The picture three times, each turned by 60 degrees."""
    shape = shapes.Shape()
    left, top = number % 4 / 4, number // 4 / 2
    edge = 0.003
    for i in range(3):
        across = shapes.turned(math.pi * i / 3 + 0.3)
        sign = 1 if i != 1 else -1
        row = []
        for u, v in ((0, 0), (1, 0), (1, 1), (0, 1)):
            at = across * (half * (1 - 2 * u)) + shapes.UP * (tall * v)
            place = (left + edge + (0.25 - 2 * edge) * (u if sign > 0 else 1 - u), top + 0.5 - edge - (0.5 - 2 * edge) * v)
            normal = shapes.unit(across * (1 - 2 * u)) * 0.8 + shapes.UP * (0.25 + 0.8 * v)
            row.append(shape.corner(at, normal, place, colour, 0.55 + 0.4 * v, False, 1))
        shape.triangles += [[row[0], row[1], row[2]], [row[0], row[2], row[3]]]
    return shape.finished()


def made(number, sheet):
    """The three shapes of a kind, its picture and its size."""
    kind = shapes.KINDS[number]
    near, middle = kind.near().finished(), kind.middle().finished()
    if number >= shapes.TREES:
        return [near, middle], None
    half = np.abs(near[0][:, :2]).max() * 1.01
    tall = near[0][:, 2].max() * 1.005
    # From far away a thin trunk would be less than a pixel, and its crown would float.
    corners = near[0].copy()
    corners[:, :2] += BARK_WIDER * corners[:, 12:13] * corners[:, 3:5]
    picture = drawn((corners, near[1]), sheet, half, tall)
    colour = picture[..., :3].sum((0, 1)) / picture[..., 3].sum()
    return [near, middle, far(kind, number, half, tall, colour)], sheets.evened(picture)


def digest(blocks):
    """As `digest` in game/scenery/src/all/images.rs."""
    total = 0xCBF29CE484222325
    for (word,) in struct.iter_unpack("<Q", blocks):
        total = (total ^ word) * 0x9E3779B97F4A7C15 % 2**64
        total ^= total >> 32
    return total


def stored(all_shapes):
    """The file that game/scenery/src/all/shapes.rs reads, and describes."""
    head, body = [], []
    for kind in all_shapes:
        for i in range(3):
            corners, triangles = kind[i] if i < len(kind) else (np.zeros((0, shapes.WIDTH)), np.zeros((0, 3), int))
            head.append(struct.pack("<II", len(corners), triangles.size))
            for corner in corners:
                normal = [int(round(part * 127)) for part in corner[3:6]]
                place = [int(round(min(max(part, 0), 1) * 65535)) for part in corner[6:8]]
                colour = [int(round(math.sqrt(min(max(part, 0), 1)) * 255)) for part in corner[8:11]]
                what = int(corner[12]) | int(corner[13]) << 1
                body.append(struct.pack("<3f2H3bB3BB", *corner[:3], *place, *normal, int(round(corner[11] * 255)), *colour, what))
            body.append(triangles.astype("<u4").tobytes())
    data = b"".join(head) + b"".join(body)
    data += b"\0" * (-len(data) % 8)
    return struct.pack("<4sIIIQ", b"TBTS", VERSION, len(all_shapes), 0, digest(data)) + data


def main():
    scans, out, file = sys.argv[1:]
    os.makedirs(out, exist_ok=True)
    first = sheets.branches(scans)
    count = len(shapes.KINDS)
    with concurrent.futures.ProcessPoolExecutor(8) as pool:
        finished = list(pool.map(made, range(count), [first] * count))
    second = np.zeros((sheets.SIDE, sheets.SIDE, 4), np.float32)
    for number, (_, picture) in enumerate(finished[: shapes.TREES]):
        top, left = number // 4 * HEIGHT, number % 4 * WIDTH
        second[top:top + HEIGHT, left:left + WIDTH] = picture
    for number, (three, _) in enumerate(finished):
        print(type(shapes.KINDS[number]).__name__, [len(shape[1]) for shape in three], "triangles")
    sheets.write(f"{out}/branches.png", first)
    sheets.write(f"{out}/trees.png", second)
    data = stored([three for three, _ in finished])
    with open(file, "wb") as target:
        target.write(data)
    print(f"{file}: {len(data) * 1e-6:.2f} MB")


if __name__ == "__main__":
    main()
