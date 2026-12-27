"""The numbers that bind the shape, read from the car file, and the few that come from the game's code."""

import math
import os
from types import SimpleNamespace

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
GRAVITY = 9.81

# The roadster's. game/view/src/all/cabin.rs, from the car's centre of mass and the ground.
EYES = (-0.17, 0.33, 1.09)
HEAD = (-0.27, 0.33, 1.03)
SEAT = 0.33
# cabin.rs: the front of the cockpit is 0.60 m behind the front axle, and the wheel 0.33 m behind that.
STEERING_WHEEL = (1.245 - 0.60 - 0.33, 0.33, 0.695)
STEERING_WHEEL_RADIUS = 0.165
STEERING_WHEEL_LEAN = 0.38


def read(path):
    """The sections of a car file. A value is a word, a number, a list of numbers, or a list of pairs."""
    sections, own = {}, None
    with open(path, encoding="utf-8") as file:
        for line in file:
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            if line.startswith("["):
                own = sections.setdefault(line.strip("[]"), {})
                continue
            name, value = (part.strip() for part in line.split("=", 1))
            if value.isalpha():
                own[name] = value
                continue
            parts = [[float(n) for n in part.split(":")] for part in value.split(",")]
            parts = [part[0] if len(part) == 1 else tuple(part) for part in parts]
            own[name] = parts[0] if len(parts) == 1 else parts
    return sections


def along(table, x):
    """Straight between the pairs of a table."""
    for (a, before), (b, after) in zip(table, table[1:]):
        if x <= b:
            share = max(0.0, (x - a) / (b - a))
            return before + share * (after - before)
    return table[-1][1]


# Of a closed car, whose driver sits further back: how far from the roadster's driver, with seat, steering wheel and
# instruments.
CLOSED = ("gt3", "touring")
MOVED = {"roadster": (0.0, 0.0, 0.0), "gt3": (-0.13, 0.02, -0.05), "touring": (-0.46, 0.04, -0.02)}


def car(name):
    """What the shape needs. Heights are above the ground when the car stands on it, and x is from the centre of mass."""
    file = read(os.path.join(ROOT, "content", "cars", f"{name}.car"))
    chassis, body, front, rear = file["chassis"], file["body"], file["front_axle"], file["rear_axle"]
    wheelbase = front["position"] - rear["position"]

    # How far the arches stay outside of the tyre's circle. A wide tyre that leans needs more.
    clear = {"front": 0.030, "rear": 0.018} if name in CLOSED else {"front": 0.015, "rear": 0.010}

    def axle(own, other, end):
        # sim/chassis/src/all/geometry.rs, hub(): the tyre sinks under what it carries.
        load = 0.5 * chassis["sprung_mass"] * abs(other["position"]) / wheelbase * GRAVITY + own["unsprung_mass"] * GRAVITY
        sink = load / own["tyre_stiffness"]
        return SimpleNamespace(
            x=own["position"],
            y=0.5 * own["track"],
            z=own["tyre_radius"] - sink,
            radius=own["tyre_radius"],
            width=own["tyre_width"],
            bump=own["bump_travel"],
            camber=own["camber"],
            toe=own["toe"],
            clear=clear[end],
        )

    moved = MOVED[name]
    place = lambda own: tuple(a + b for a, b in zip(own, moved))
    return SimpleNamespace(
        name=name,
        is_closed=name in CLOSED,
        moved=moved,
        eyes=place(EYES),
        steering_wheel=place(STEERING_WHEEL),
        # game/view/src/all/camera.rs, onboard(): 0.42 m behind the front axle.
        bonnet_camera=(front["position"] - 0.42, 0.0, 1.00),
        front=axle(front, rear, "front"),
        rear=axle(rear, front, "rear"),
        wheelbase=wheelbase,
        mass_height=chassis["mass_height"],
        lock=chassis["steering_lock"],
        ackermann=chassis["ackermann"],
        caster=chassis["steering_trail"] / front["tyre_radius"],
        body=SimpleNamespace(**body),
    )


def steered(car, mean, side):
    """How far a front wheel points to the left and leans to the left, in rad, as in geometry.rs, steered()."""
    share = side * car.ackermann * car.front.y / car.wheelbase
    sin, cos = math.sin(mean), math.cos(mean)
    steer = mean + math.atan2(share * sin * sin, 1 - share * sin * cos)
    return steer, car.caster * math.sin(steer)
