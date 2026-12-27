"""The zones of a car's paint, which the game colours one by one: a livery. The triangles are cut along the zones' edges, so
the edges are sharp without a texture."""

import numpy as np

from .surface import Mesh, divided, joined

# In the order of their numbers in the game, 0 to 7.
ZONES = ("paint", "stripe", "paint middle", "paint low", "paint nose", "paint tail", "paint flash", "paint roof")
# The edges on the flanks lean forward by so much for each metre up.
LEAN = 0.9
# Where they are at half height, from the axles: nose from the front one, and tail and flash from the rear one.
NOSE, TAIL, FLASH = -0.45, 0.15, 0.50


class Zones:
    """The cuts of one car. Lengths are in m, x from the centre of mass and z from the ground."""

    def __init__(self, car, stripes, lowest, low, half, rise=0.03):
        """`stripes` are the edges of each stripe on the left half, from the car's middle. They lie on the upper side, down
        to the two heights `lowest`, behind and in front. `low` is the lowest band's edge at x = 0, which goes up by
        `rise` for each metre ahead, and `half` the height at which the flanks' edges are measured."""
        self.stripes, self.lowest, self.low, self.half, self.rise = stripes, lowest, low, half, rise
        self.edges = (("paint nose", car.front.x + NOSE, 1), ("paint tail", car.rear.x + TAIL, -1), ("paint flash", car.rear.x + FLASH, -1))

    def split(self, mesh, is_roof=False):
        """The mesh as {zone: mesh}, without the empty ones."""
        found = {}

        def put(zone, *meshes):
            meshes = [own for own in meshes if len(own.triangles)]
            if meshes:
                found[zone] = joined(meshes)

        x, _, z = mesh.points[mesh.triangles].mean(axis=1).T
        # Whole triangles, so that the stripes end at a panel's edge where one is near.
        is_top = z > np.where(x > 0, self.lowest[1], self.lowest[0])
        below, top = (Mesh(mesh.points, mesh.triangles[which], mesh.normals) for which in (~is_top, is_top))
        stripes, middle = [], []
        for near, far in self.stripes:
            top, between = cut(top, top.points[:, 1] - near)
            top, stripe = cut(top, top.points[:, 1] - far)
            stripes.append(stripe)
            middle.append(between)
        put("stripe", *stripes)
        put("paint middle", *middle)
        if is_roof:
            put("paint roof", below, top)
            return found
        parts = []
        for part in (below, top):
            part, low = cut(part, part.points[:, 2] - self.low - self.rise * part.points[:, 0])
            own = {"paint low": low}
            for zone, place, side in self.edges:
                own[zone], part = cut(part, side * (part.points[:, 0] - place - LEAN * (part.points[:, 2] - self.half)))
            parts.append({**own, "paint": part})
        for zone in parts[0]:
            put(zone, *(part[zone] for part in parts))
        return found

    def add(self, add, mesh, is_roof=False):
        for zone, part in self.split(mesh, is_roof).items():
            add("body", zone, part)


def cut(mesh, side):
    """`divided`, also of nothing."""
    return divided(mesh, side) if len(mesh.triangles) else (mesh, mesh)
