"""The pictures that trees are made of: branches that are put together from scans of twigs and leaves, and strips of bark."""

import concurrent.futures
import math
import subprocess

import numpy as np

SIDE = 2048
# The mean of a picture's colours. The shader takes it as "no change", so the colour of a corner is that of the leaves.
MEAN = 0.2


def linear(x):
    return np.where(x <= 0.04045, x / 12.92, ((x + 0.055) / 1.055) ** 2.4)


def encoded(x):
    return np.where(x <= 0.0031308, x * 12.92, 1.055 * np.maximum(x, 1e-9) ** (1 / 2.4) - 0.055)


def read(path, side):
    """From 0 to 1, as the file has it."""
    done = subprocess.run(
        ["ffmpeg", "-nostdin", "-v", "error", "-i", path, "-vf", f"scale={side}:{side}:flags=area", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"],
        check=True, capture_output=True)
    return np.frombuffer(done.stdout, np.uint8).reshape(side, side, 3).astype(np.float32) / 255


def write(path, picture):
    """Linear RGB and alpha."""
    out = np.concatenate([encoded(np.clip(picture[..., :3], 0, 1)), np.clip(picture[..., 3:], 0, 1)], axis=2)
    out = (out * 255 + 0.5).astype(np.uint8)
    height, width = out.shape[:2]
    subprocess.run(
        ["ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", f"{width}x{height}", "-i", "-",
         "-frames:v", "1", "-fflags", "+bitexact", "-flags:v", "+bitexact", path], input=out.tobytes(), check=True)


class Sprite:
    """A twig or a leaf, linear and times its alpha, whose stalk is in the middle of its lower edge."""

    def __init__(self, colour, alpha, box):
        height, width = alpha.shape
        x0, y0, x1, y1 = (int(round(part)) for part in (box[0] * width, box[1] * height, box[2] * width, box[3] * height))
        alpha = alpha[y0:y1, x0:x1]
        used = np.argwhere(alpha > 0.5)
        (top, left), (bottom, right) = used.min(0), used.max(0) + 1
        alpha = alpha[top:bottom, left:right]
        colour = colour[y0:y1, x0:x1][top:bottom, left:right]
        self.levels = [np.dstack([colour * alpha[..., None], alpha])]
        # Where the stalk leaves the picture, from its left edge.
        foot = np.argwhere(alpha[-max(3, alpha.shape[0] // 40):] > 0.5)
        self.stalk = float(foot[:, 1].mean() / alpha.shape[1]) if len(foot) else 0.5
        while min(self.levels[-1].shape[:2]) > 8:
            level = self.levels[-1]
            level = level[: level.shape[0] // 2 * 2, : level.shape[1] // 2 * 2]
            self.levels.append((level[::2, ::2] + level[1::2, ::2] + level[::2, 1::2] + level[1::2, 1::2]) / 4)
        self.shape = self.levels[0].shape[:2]
        self.mean = self.levels[0][..., :3].sum((0, 1)) / self.levels[0][..., 3].sum()


class Canvas:
    """A picture to stamp on, in units of its own: x to the right and y up, with (0, 0) in the middle of the lower edge."""

    def __init__(self, width, height, per_unit):
        self.pixels = np.zeros((height, width, 4), np.float32)
        self.per_unit = per_unit

    def stamp(self, sprite, x, y, angle, length, shade, wide=1.0):
        """`angle` is that of the sprite's tip from straight up, to the left, in rad. `wide` below 0 mirrors it."""
        height, width = self.pixels.shape[:2]
        rows, columns = sprite.shape
        scale = length * self.per_unit / rows
        level = min(max(0, int(round(-math.log2(max(scale, 1e-3))))), len(sprite.levels) - 1)
        image = sprite.levels[level]
        size = (length, abs(wide) * length * columns / rows)
        at_x, at_y = width / 2 + x * self.per_unit, height - y * self.per_unit
        reach = self.per_unit * math.hypot(size[0], size[1])
        x0, x1 = max(0, int(at_x - reach)), min(width, int(at_x + reach) + 1)
        y0, y1 = max(0, int(at_y - reach)), min(height, int(at_y + reach) + 1)
        if x0 >= x1 or y0 >= y1:
            return
        down, right = np.mgrid[y0:y1, x0:x1].astype(np.float32) + 0.5
        dx, dy = (right - at_x) / self.per_unit, (at_y - down) / self.per_unit
        sine, cosine = math.sin(angle), math.cos(angle)
        along, across = -dx * sine + dy * cosine, dx * cosine + dy * sine
        v = (1 - along / size[0]) * image.shape[0] - 0.5
        u = (sprite.stalk + across / size[1] * (1 if wide > 0 else -1)) * image.shape[1] - 0.5
        inside = (u > -1) & (v > -1) & (u < image.shape[1]) & (v < image.shape[0])
        if not inside.any():
            return
        found = np.zeros(u.shape + (4,), np.float32)
        u0, v0 = np.floor(u).astype(int), np.floor(v).astype(int)
        for du in (0, 1):
            for dv in (0, 1):
                column, row = u0 + du, v0 + dv
                good = inside & (column >= 0) & (row >= 0) & (column < image.shape[1]) & (row < image.shape[0])
                weight = (1 - np.abs(u - column)) * (1 - np.abs(v - row))
                found[good] += image[row[good], column[good]] * weight[good][:, None]
        found[..., :3] *= shade
        below = self.pixels[y0:y1, x0:x1]
        below[:] = found + below * (1 - found[..., 3:])

    def stalk(self, points, thick, sprite):
        """A thin line through points. It is darker and redder than the sprite, whose colour the picture loses in the end."""
        colour = sprite.mean * np.array([0.55, 0.36, 0.36])
        height, width = self.pixels.shape[:2]
        down, right = np.mgrid[0:height, 0:width].astype(np.float32) + 0.5
        dx, dy = (right - width / 2) / self.per_unit, (height - down) / self.per_unit
        for i, ((x0, y0), (x1, y1)) in enumerate(zip(points, points[1:])):
            size = max((x1 - x0) ** 2 + (y1 - y0) ** 2, 1e-9)
            share = np.clip(((dx - x0) * (x1 - x0) + (dy - y0) * (y1 - y0)) / size, 0, 1)
            off = np.hypot(dx - x0 - share * (x1 - x0), dy - y0 - share * (y1 - y0))
            half = thick * (1 - (i + share) / len(points)) * 0.5 + 0.001
            solid = np.clip((half - off) * self.per_unit + 0.5, 0, 1)[..., None]
            line = np.concatenate([np.array(colour, np.float32) * solid, solid], axis=2)
            self.pixels = (line + self.pixels * (1 - solid)).astype(np.float32)

    def finished(self):
        """Linear colours that aren't times their alpha, whose mean is `MEAN`."""
        return evened(self.pixels)


def evened(pixels):
    alpha = pixels[..., 3:]
    colour = pixels[..., :3] / np.maximum(alpha, 1e-4)
    mean = pixels[..., :3].sum((0, 1)) / max(alpha.sum(), 1e-6)
    return np.concatenate([np.minimum(colour * (MEAN / np.maximum(mean, 1e-6)), 1), alpha], axis=2)


def bough(twigs, dice):
    """A spruce's, 2.4 m long and seen from above."""
    long = 2.4
    canvas = Canvas(512, 1024, 1024 / long)
    canvas.stalk([(0, 0), (0.01, 1.2), (0, long * 0.93)], 0.035, twigs[0])
    stamps = []
    y = 0.10
    side = 1
    while y < long * 0.95:
        share = y / long
        reach = 0.62 * min(1.0, 0.40 + 1.8 * share) * (1 - share) ** 0.85 + 0.05
        lean = math.radians(dice.uniform(48, 62) - 16 * share)
        # A branch of the second order, and its twigs from the stem outwards.
        steps = max(1, int(reach / 0.11))
        for i in range(steps):
            out = reach * (i + 0.2) / steps
            x0, y0 = side * out * math.sin(lean), y + out * math.cos(lean)
            for turn in ((-0.55, 0.55) if i % 2 == 0 else (0.45, -0.45)):
                stamps.append((0.5 + 0.4 * i / steps, twigs[dice.integers(len(twigs))], x0, y0, -side * lean + turn, dice.uniform(0.17, 0.24)))
        x0, y0 = side * reach * 0.86 * math.sin(lean), y + reach * 0.86 * math.cos(lean)
        stamps.append((1.0, twigs[dice.integers(len(twigs))], x0, y0, -side * lean, 0.24))
        side = -side
        y += dice.uniform(0.036, 0.052)
    for i in range(11):
        stamps.append((0.95, twigs[dice.integers(len(twigs))], 0, 0.15 + i * 0.2, dice.uniform(-0.35, 0.35), 0.26))
    stamps.append((1.0, twigs[0], 0, long - 0.27, 0, 0.26))
    for depth, twig, x, y, angle, length in sorted(stamps, key=lambda stamp: stamp[0]):
        y = min(y, long - length * abs(math.cos(angle)) - 0.01)
        canvas.stamp(twig, x, y, angle, length, 0.40 + 0.65 * depth * dice.uniform(0.85, 1.1), dice.choice([-1, 1]))
    return canvas.finished()


def tuft(twigs, dice):
    """The end of a pine's branch, 1 m across."""
    canvas = Canvas(512, 512, 512 / 1.0)
    ends = []
    for i in range(7):
        angle = math.radians(-66 + 22 * i + dice.uniform(-7, 7))
        reach = dice.uniform(0.40, 0.62)
        end = (reach * math.sin(-angle) * 0.72, 0.05 + reach * math.cos(angle))
        canvas.stalk([(0, 0), (end[0] * 0.5, end[1] * 0.45), end], 0.018, twigs[0])
        ends.append((angle, end))
    for layer, count in ((0.45, 22), (0.75, 24), (1.05, 22)):
        for i in range(count):
            angle, end = ends[i % len(ends)]
            share = dice.uniform(0.25, 1.0)
            x, y = end[0] * share, 0.02 + end[1] * share
            lean = angle + dice.uniform(-0.75, 0.75)
            length = dice.uniform(0.24, 0.33)
            tip = y + length * math.cos(lean)
            if tip > 0.98 or abs(x - length * math.sin(lean)) > 0.48:
                continue
            canvas.stamp(twigs[dice.integers(len(twigs))], x, y, lean, length, layer * dice.uniform(0.85, 1.1), dice.choice([-1, 1]))
    return canvas.finished()


def spray(leaves, dice, size, count):
    """A twig full of leaves, 1 m across. `size` is the length of a leaf in m."""
    canvas = Canvas(512, 512, 512 / 1.0)
    lines = []
    for i in range(9):
        angle = math.radians(-72 + 18 * i + dice.uniform(-6, 6))
        reach = dice.uniform(0.62, 0.86) * (1 - 0.30 * abs(angle))
        bend = dice.uniform(-0.05, 0.05)
        middle = (-0.5 * reach * math.sin(angle) + bend, 0.5 * reach * math.cos(angle))
        line = [(0, 0), middle, (-reach * math.sin(angle) * 0.8, 0.08 + reach * math.cos(angle))]
        canvas.stalk(line, 0.012, leaves[0])
        lines.append((angle, line))
    for layer in (0.24, 0.52, 0.95, 1.35):
        for i in range(count // 4):
            angle, line = lines[i % len(lines)]
            share = dice.uniform(0.15, 1.0) ** 0.7 * 2
            a, b = (line[0], line[1]) if share < 1 else (line[1], line[2])
            share %= 1.0
            x, y = a[0] + (b[0] - a[0]) * share, a[1] + (b[1] - a[1]) * share
            x, y = x + dice.normal(0, 0.035), y + dice.normal(0, 0.035)
            lean = angle + dice.uniform(-1.3, 1.3)
            length = size * dice.uniform(0.75, 1.15)
            if not 0.0 < y + length * math.cos(lean) < 0.985 or abs(x - length * math.sin(lean)) > 0.485:
                continue
            wide = dice.uniform(0.55, 1.0) * dice.choice([-1, 1])
            canvas.stamp(leaves[dice.integers(len(leaves))], x, max(y, 0.0), lean, length, layer * dice.uniform(0.8, 1.15), wide)
    return canvas.finished()


def bark(path):
    """512 by 1024 pixels, the scan twice above itself."""
    colour = linear(read(path, 512))
    colour = colour * (MEAN / colour.mean((0, 1)))
    # Stains as large as the scan would show that it repeats.
    broad = colour.mean(2)
    broad = np.fft.ifft2(np.fft.fft2(broad) * np.exp(-((np.fft.fftfreq(512)[:, None] ** 2 + np.fft.fftfreq(512)[None] ** 2) * (2 * math.pi * 45) ** 2) / 2)).real
    colour = colour * (MEAN / np.maximum(broad, 0.02))[..., None]
    colour = np.concatenate([colour, colour], axis=0)
    return np.dstack([np.minimum(colour, 1), np.ones(colour.shape[:2])]).astype(np.float32)


# Where each picture is on the first sheet, in quarters of its side: left, top, right, bottom.
PLACES = {
    "bough 0": (0, 0, 1, 2),
    "bough 1": (1, 0, 2, 2),
    "tuft 0": (2, 0, 3, 1),
    "tuft 1": (3, 0, 4, 1),
    "beech 0": (2, 1, 3, 2),
    "beech 1": (3, 1, 4, 2),
    "oak 0": (0, 2, 1, 3),
    "oak 1": (1, 2, 2, 3),
    "fern 0": (0, 3, 0.5, 4),
    "fern 1": (0.5, 3, 1, 4),
    "fern 2": (1, 3, 1.5, 4),
    "bark spruce": (2, 2, 2.5, 4),
    "bark pine": (2.5, 2, 3, 4),
    "bark beech": (3, 2, 3.5, 4),
    "bark oak": (3.5, 2, 4, 4),
}


THIRDS = [(x / 3, y / 3, (x + 1) / 3, (y + 1) / 3) for y in range(3) for x in range(3)]
HALVES = [(x / 3 + 0.01, y / 2 + 0.01, (x + 1) / 3 - 0.01, (y + 1) / 2 - 0.02) for y in range(2) for x in range(3)]
# The scans of twigs and leaves: colour, alpha, pixels along a side, and where each one is.
SCANS = {
    "fir": ("fir_twig.png", "fir_twig_alpha.png", 2048,
            [(0.64, 0.03, 0.96, 0.39), (0.30, 0.39, 0.66, 0.79), (0.18, 0.04, 0.44, 0.32), (0.62, 0.42, 0.97, 0.84)]),
    "pine": ("pine_twig.png", "pine_twig_alpha.png", 2048, [(0.037, 0.044, 0.221, 0.300)]),
    "beech": ("LeafSet024_1K-JPG_Color.jpg", "LeafSet024_1K-JPG_Opacity.jpg", 1024, THIRDS),
    "oak": ("LeafSet016_1K-JPG_Color.jpg", "LeafSet016_1K-JPG_Opacity.jpg", 1024, HALVES),
    "fern": ("fern.png", "fern_alpha.png", 1024, [(0.09, 0.10, 0.24, 0.95), (0.31, 0.02, 0.455, 0.77), (0.71, 0.10, 0.84, 0.90)]),
}
BARKS = {"spruce": "fir_bark.png", "pine": "Bark004_1K-JPG_Color.jpg", "beech": "fir_bark.png", "oak": "Bark012_1K-JPG_Color.jpg"}


def picture(name, scans):
    """One of `PLACES`. Each has dice of its own, so that a change of one leaves the others as they are."""
    kind, which = name.split()
    if kind == "bark":
        return bark(f"{scans}/{BARKS[which]}")[:, 128:384]
    dice = np.random.default_rng([*name.encode()])
    colour, alpha, side, boxes = SCANS[{"bough": "fir", "tuft": "pine"}.get(kind, kind)]
    colour, alpha = linear(read(f"{scans}/{colour}", side)), read(f"{scans}/{alpha}", side)[..., 0]
    sprites = [Sprite(colour, alpha, box) for box in boxes]
    if kind == "bough":
        return bough(sprites, dice)
    if kind == "tuft":
        return tuft(sprites, dice)
    if kind == "fern":
        canvas = Canvas(256, 512, 512)
        canvas.stamp(sprites[int(which)], 0, 0, 0, 0.98, 1.0)
        return canvas.finished()
    return spray(sprites, dice, 0.105 if kind == "beech" else 0.13, 300 if kind == "beech" else 260)


def branches(scans):
    """The first sheet. `scans` is the folder of the scans."""
    sheet = np.zeros((SIDE, SIDE, 4), np.float32)
    quarter = SIDE // 4
    with concurrent.futures.ProcessPoolExecutor(8) as pool:
        pictures = pool.map(picture, PLACES, [scans] * len(PLACES))
        for (left, top, right, bottom), found in zip(PLACES.values(), pictures):
            sheet[int(top * quarter):int(bottom * quarter), int(left * quarter):int(right * quarter)] = found
    return sheet
