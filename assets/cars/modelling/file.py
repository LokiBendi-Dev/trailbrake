"""What all cars' scripts share: materials, the parts of a car, and the way into Blender and out as glTF."""

import argparse
import os
import sys

import bpy
import numpy as np

from . import dimensions, fit, pictures, shade, steering
from .paint import ZONES
from .surface import Mesh, joined

# Colour, roughness and metal of each material. The game has its own; these are for whoever opens the file.
MATERIALS = {
    **{zone: ((0.80, 0.36, 0.015), 0.30, 0.0) for zone in ZONES},
    "dark plastic": ((0.030, 0.030, 0.034), 0.60, 0.0),
    "glass": ((0.10, 0.12, 0.14), 0.05, 0.0),
    "lamp": ((0.90, 0.90, 0.88), 0.15, 0.0),
    "brake lamp": ((0.42, 0.012, 0.010), 0.20, 0.0),
    "mirror": ((0.75, 0.78, 0.80), 0.05, 1.0),
    "alloy": ((0.42, 0.43, 0.46), 0.35, 1.0),
    "rubber": ((0.030, 0.030, 0.033), 0.85, 0.0),
    "brake disc": ((0.30, 0.29, 0.28), 0.40, 1.0),
    "caliper": ((0.70, 0.030, 0.020), 0.40, 0.0),
    "cloth": ((0.055, 0.050, 0.050), 0.90, 0.0),
    "leather": ((0.022, 0.022, 0.024), 0.60, 0.0),
    "suit": ((0.030, 0.055, 0.20), 0.85, 0.0),
    "helmet": ((0.80, 0.80, 0.80), 0.25, 0.0),
    "visor": ((0.015, 0.020, 0.035), 0.10, 0.0),
    "stripe": ((0.016, 0.016, 0.018), 0.30, 0.0),
    "lining": ((0.040, 0.040, 0.044), 0.90, 0.0),
    "steel": ((0.12, 0.12, 0.13), 0.45, 1.0),
    "instrument": ((0.010, 0.010, 0.012), 0.50, 0.0),
    "marking": ((0.80, 0.80, 0.76), 0.90, 0.0),
    "mark": ((0.85, 0.55, 0.03), 0.90, 0.0),
    "belt": ((0.55, 0.035, 0.020), 0.90, 0.0),
    "thread": ((0.62, 0.20, 0.012), 0.90, 0.0),
}
GLASS_ALPHA = 0.35


class Parts:
    """Meshes by part and material, in the game's axes. Each part has a place, to which its points are relative."""

    def __init__(self):
        self.meshes, self.places, self.turns = {}, {}, {}
        # Places without a mesh that only some cars have, as {name: (place, turn)}.
        self.markers = {}
        # How much of the sky each point sees, as `shade` fills it in. The lists are like those of `meshes`.
        self.opens = {}

    def add(self, part, material, mesh, is_mirrored=True):
        assert material in MATERIALS, material
        # Blender doesn't take a triangle that has a corner twice.
        a, b, c = mesh.triangles.T
        mesh = Mesh(mesh.points, mesh.triangles[(a != b) & (b != c) & (c != a)], mesh.normals).compacted()
        self.meshes.setdefault(part, []).append((material, mesh.both_sides() if is_mirrored else mesh))

    def put(self, part, place, turn=None):
        self.places[part] = np.asarray(place, float)
        self.turns[part] = np.eye(3) if turn is None else turn

    def by_material(self, part):
        result = {}
        for material, mesh in self.meshes[part]:
            result.setdefault(material, []).append(mesh)
        return {material: joined(meshes) for material, meshes in sorted(result.items())}

    def opens_by_material(self, part):
        """In the order of the points of `by_material`."""
        result = {}
        for (material, _), values in zip(self.meshes[part], self.opens[part]):
            result.setdefault(material, []).append(values)
        return {material: np.concatenate(values) for material, values in sorted(result.items())}

    def whole(self, part):
        """In the car's place, from the ground up."""
        mesh = joined([mesh for _, mesh in self.meshes[part]])
        return mesh.turned(self.turns[part]).moved(self.places[part])


# --- Into Blender, and out as glTF ----------------------------------------------------------------------------------

# From the game's axes (x forward, y left, z up) to Blender's, where a car looks to -y. Blender's exporter turns that into
# glTF's x left, y up and z forward.
AXES = np.array([[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]])


def materials():
    result = {}
    for name, (colour, rough, metal) in MATERIALS.items():
        own = bpy.data.materials.new(name)
        own.use_nodes = True
        shader = own.node_tree.nodes["Principled BSDF"]
        shader.inputs["Base Color"].default_value = (*colour, 1)
        shader.inputs["Roughness"].default_value = rough
        shader.inputs["Metallic"].default_value = metal
        if name == "glass":
            shader.inputs["Alpha"].default_value = GLASS_ALPHA
        own.use_backface_culling = True
        result[name] = own
    return result


def matrix_of(place, turn):
    from mathutils import Matrix

    whole = np.eye(4)
    whole[:3, :3] = AXES @ turn @ AXES.T
    whole[:3, 3] = AXES @ place
    return Matrix(whole.tolist())


def export(parts, car, path):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    known, scene = materials(), bpy.context.scene
    down = np.array([0, 0, -car.mass_height])
    for part in sorted(parts.meshes):
        data = bpy.data.meshes.new(part)
        thing = bpy.data.objects.new(part, data)
        points, triangles, normals, slots, first = [], [], [], [], 0
        for slot, (material, mesh) in enumerate(parts.by_material(part).items()):
            data.materials.append(known[material])
            points.append(mesh.points @ AXES.T)
            normals.append(mesh.normals @ AXES.T)
            triangles.append(mesh.triangles + first)
            slots += [slot] * len(mesh.triangles)
            first += len(mesh.points)
        data.from_pydata(np.concatenate(points).tolist(), [], np.concatenate(triangles).tolist())
        data.polygons.foreach_set("material_index", slots)
        data.polygons.foreach_set("use_smooth", [True] * len(slots))
        # A grey for each point, which the exporter writes as it is.
        grey = np.concatenate(list(parts.opens_by_material(part).values()))
        colours = data.color_attributes.new("open", "FLOAT_COLOR", "POINT")
        colours.data.foreach_set("color", np.column_stack([grey, grey, grey, np.ones(len(grey))]).astype(np.float32).ravel())
        data.color_attributes.active_color = colours
        data.normals_split_custom_set_from_vertices(np.concatenate(normals).tolist())
        thing.matrix_world = matrix_of(parts.places[part] + down, parts.turns[part])
        scene.collection.objects.link(thing)
    markers = {
        "driver_eye": (car.eyes, np.eye(3)),
        "bonnet_camera": (car.bonnet_camera, np.eye(3)),
        "steering_axis": (car.steering_wheel, steering.lean()),
        **parts.markers,
    }
    for name, (place, turn) in markers.items():
        empty = bpy.data.objects.new(name, None)
        empty.empty_display_size = 0.1
        empty.matrix_world = matrix_of(np.asarray(place) + down, turn)
        scene.collection.objects.link(empty)
    bpy.context.view_layer.update()
    bpy.ops.export_scene.gltf(filepath=path, export_format="GLB", export_yup=True, export_normals=True, export_tangents=False,
                              export_texcoords=False, export_materials="EXPORT", export_vertex_color="ACTIVE", export_animations=False, export_skins=False,
                              export_morph=False, export_cameras=False, export_lights=False, export_extras=False)


# How Blender thins out triangles depends on how many threads it has, so all cars' own files are made with the same number.
THREADS = "8"


def has_threads():
    """Whether Blender was started with that number."""
    before = sys.argv[: sys.argv.index("--")] if "--" in sys.argv else sys.argv
    return any(name in ("-t", "--threads") and number == THREADS for name, number in zip(before, before[1:]))


def main(name, build, checks=fit.check):
    """What each car's script does: `build(car)` gives its parts, and `checks(parts, car)` what is wrong with them."""
    here = os.path.join(dimensions.ROOT, "assets", "cars")
    script, own = f"{name}.py", os.path.join(here, f"{name}.glb")
    parser = argparse.ArgumentParser(prog=script)
    parser.add_argument("--out", default=own, help="the file to write")
    parser.add_argument("--pictures", help="also draws the file from all sides into this folder")
    parser.add_argument("--samples", type=int, default=64, help="for each pixel of a picture")
    parser.add_argument("--views", help="only these views, separated by commas")
    parser.add_argument("--look", choices=("grey", "colour", "shade"), default="grey", help="what the pictures show")
    parser.add_argument("--size", type=int, default=100, help="of the pictures, in percent")
    parser.add_argument("--draft", action="store_true", help="also writes a model that doesn't fit, but only with --out")
    options = parser.parse_args(sys.argv[sys.argv.index("--") + 1 :] if "--" in sys.argv else [])
    if os.path.abspath(options.out) == own and not has_threads():
        sys.exit(f"{script}: start Blender with -t {THREADS} to write the car's own file, or some triangles move for no reason")
    car = dimensions.car(name)
    parts = build(car)
    faults = checks(parts, car)
    if faults:
        for fault in faults:
            print(f"{script}:", fault, file=sys.stderr)
        if not options.draft or os.path.abspath(options.out) == own:
            sys.exit(f"{script}: the model doesn't fit, so nothing was written")
    print("Soft shade:")
    shade.shade(parts)
    export(parts, car, os.path.abspath(options.out))
    print("wrote", options.out, os.path.getsize(options.out), "bytes")
    if options.pictures:
        views = options.views.split(",") if options.views else None
        pictures.draw(os.path.abspath(options.out), car, os.path.abspath(options.pictures), options.samples, views, options.size, options.look)
