"""Builds the car's model: assets/cars/roadster.glb. README.md beside it says how to run this and what is in the file.

    blender --background --factory-startup --python assets/cars/roadster.py -- [--out FILE] [--pictures FOLDER]
"""

import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from modelling import body, cabin, driver, file, fittings, steering, wheels  # noqa: E402


def build(car):
    parts = file.Parts()
    panels, ground, lamp_frame = body.build(car, parts.add)
    fittings.build(car, parts.add, panels, ground, lamp_frame)
    cabin.build(car, parts.add, panels, ground)
    driver.build(parts.add)
    steering.build(parts.add)
    for name, axle in (("front", car.front), ("rear", car.rear)):
        place = (axle.x, axle.y, axle.z)
        parts.add(f"tyre_{name}", "rubber", wheels.tyre(axle), False)
        parts.add(f"rim_{name}", "alloy", wheels.rim(axle), False)
        parts.add(f"rim_{name}", "brake disc", wheels.disc(axle), False)
        parts.add(f"caliper_{name}", "caliper", wheels.caliper(name == "front"), False)
        for part in ("tyre", "rim", "caliper"):
            parts.put(f"{part}_{name}", place)
    parts.put("steering_wheel", car.steering_wheel, steering.lean())
    for part in parts.meshes:
        if part not in parts.places:
            # The origin of the file is the body's centre of mass.
            parts.put(part, (0, 0, 0))
    return parts


file.main("roadster", build)
