#!/usr/bin/python3 -I
"""Tests the tool: shapes and speeds that were worked out by hand, and layouts with a mistake that it has to find."""
import base64
import contextlib
import copy
import http.client
import io
import json
import math
import multiprocessing
import os
import socket
import subprocess
import sys
import tempfile
import threading
import time
import unittest
import zipfile
from concurrent.futures import ProcessPoolExecutor
from http.server import ThreadingHTTPServer
from pathlib import Path
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

import check
import maker
import track
from circuit import CROSSFALL, Circuit
from geometry import FREE, LEFT, RIGHT, Centreline, Corner, Heights, LayoutError, Straight
from ground import Ground
from lap import GRIP_USED, Car, Lap, racing_line, read_car
from plan import INSIDE, LEAST_RADIUS, OUTSIDE, Plan, gentle
from props import KINDS, MOST_ROWS, Land, Placed, density_for, planted
from sketch import corners_of

CAR = Car(read_car(track.car_file("roadster")))
layout, hills, street = track.load("falkenbruch"), track.load("rabenkamm"), track.load("moewenkai")


# m from the line, m to the left, and the height there by `sim/track`.
GROUND = [(-440, 35, -2.22), (-440, 65, -5.90), (-320, 80, -4.40), (-20, 20, -0.03), (160, 50, 1.31), (220, 65, 2.90)]


def square(ease):
    """Four right turns of 90 degrees with a radius of 50 m, and straights of 100 m."""
    corners = [Corner(i + 1, f"Corner {i + 1}", RIGHT, [(50, 90)], [ease, ease]) for i in range(4)]
    return [Straight(100), corners[0], Straight(100), corners[1], Straight(FREE), corners[2], Straight(FREE), corners[3]]


class Geometry(unittest.TestCase):
    def test_a_square_with_round_corners(self):
        line = Centreline(square(0), 0)
        # 400 m of straights and a whole circle.
        self.assertAlmostEqual(line.length, 400 + 100 * math.pi, 6)
        x, y, angle, _ = line.at(100 + 25 * math.pi)
        self.assertAlmostEqual(math.dist((x, y), (150, -50)), 0, 6)
        self.assertAlmostEqual(angle, -math.pi / 2, 9)
        self.assertAlmostEqual(math.dist(line.beside(50, 3), (50, 3)), 0, 9)

    def test_an_easing_curve_bends_evenly(self):
        line = Centreline(square(20), 0)
        # Half of each easing curve's 20 m counts as arc, so a corner is 20 m longer.
        self.assertAlmostEqual(line.length, 400 + 100 * math.pi + 80, 6)
        self.assertAlmostEqual(line.at(110)[3], -0.01, 9)
        # After u m of a clothoid of 20 m, the heading is u^2 / (2 * 20 * 50).
        self.assertAlmostEqual(line.at(110)[2], -100 / 2000, 9)

    def test_a_lap_that_does_not_close(self):
        elements = square(0)
        elements[1] = Corner(1, "Too far", RIGHT, [(50, 91)], [0, 0])
        with self.assertRaises(LayoutError):
            Centreline(elements, 0)

    def test_heights(self):
        # A closed spline through four points of a sine is close to it.
        heights = Heights([(0, 0), (25, 1), (50, 0), (75, -1)], 100)
        self.assertAlmostEqual(heights.at(12.5)[0], math.sin(math.pi / 4), delta=0.02)
        self.assertAlmostEqual(heights.at(25)[1], 0, 9)


    def test_the_ground_beside_the_road(self):
        circuit = Circuit(hills)
        for s, offset, height in GROUND:
            self.assertAlmostEqual(circuit.lie.height(s, offset), height, delta=0.05, msg=(s, offset))

    def test_the_ground_beside_a_road_that_leans_a_lot(self):
        # The heights are those of sim/track again. There, an offset is along the road's surface.
        circuit = Circuit(Plan("Oval", 12, [(x, y, 40, 15.0) for x, y, _ in OVAL]))
        for s, offset, height in ((287, -60, 4.465), (287, -36, 4.829), (287, -10, 2.492), (287, 30, -2.535), (354, -36, 4.943)):
            self.assertAlmostEqual(circuit.lie.height(s, offset * math.cos(math.radians(15))), height, delta=0.05, msg=(s, offset))


class Speed(unittest.TestCase):
    def test_the_car(self):
        # By the car's file it does 68.4 m/s: there, the engine gives the drag, the rolling
        # resistance, and a little for the tyres' slip.
        speed = 68.4
        self.assertAlmostEqual(CAR.push(speed, 6)[0] / (CAR.drag * speed ** 2 + 128), 1, delta=0.03)
        self.assertAlmostEqual(CAR.height, 0.449, 3)
        self.assertAlmostEqual(CAR.front_share, 0.47, 3)

    def test_a_circle_is_driven_at_the_limit(self):
        n = 200
        places = [(100 * math.cos(2 * math.pi * i / n), 100 * math.sin(2 * math.pi * i / n)) for i in range(n)]
        lap = Lap(CAR, [i * math.pi for i in range(n)], places, [0] * n, [0] * n, [0] * n)
        expected = math.sqrt(GRIP_USED * CAR.lateral(9.81, 32) * 100)
        self.assertAlmostEqual(max(lap.speed), expected, delta=0.02 * expected)

    def test_the_racing_line(self):
        n = 360
        line = Centreline(square(20), 0)
        points, normals = [], []
        for i in range(n):
            x, y, angle, _ = line.at(i * line.length / n)
            points.append((x, y))
            normals.append((-math.sin(angle), math.cos(angle)))
        offsets = racing_line(points, normals, [-5] * n, [5] * n, 3, 8)
        self.assertTrue(all(-5 < o < 5 for o in offsets))
        # Inside at the apex of a right turn, and outside between two of them.
        corner = line.corners[1]
        self.assertAlmostEqual(offsets[round(corner.middle / line.length * n)], -5, delta=0.5)
        between = 0.5 * (corner.end + line.corners[2].start)
        self.assertAlmostEqual(offsets[round(between / line.length * n)], 5, delta=0.5)


class Mistakes(unittest.TestCase):
    """Each changes one thing in the real layout, and looks for the error that this has to give."""

    def setUp(self):
        self.saved = [(of, name, getattr(of, name)) for of in (layout, hills, street) for name in ("ELEMENTS", "walls", "heights", "trees", "stands", "ground", "bumps", "TARGETS")]
        self.walls = layout.walls
        layout.ELEMENTS = copy.deepcopy(layout.ELEMENTS)

    def tearDown(self):
        for of, name, value in self.saved:
            setattr(of, name, value)

    def errors(self, of=layout):
        return "\n".join(check.layout_errors(Circuit(of)))

    def corner(self, number):
        return next(e for e in layout.ELEMENTS if isinstance(e, Corner) and e.number == number)

    def left_walls(self, change):
        walls = self.walls
        layout.walls = lambda at: {**walls(at), LEFT: [(s, change(offset)) for s, offset in walls(at)[LEFT]]}

    def test_the_layout_itself(self):
        self.assertEqual(self.errors(), "")

    def test_stretches_on_each_other(self):
        # Dachsbau's centreline is 138 m from the long stretch's, and its wall is 32 m out.
        walls = self.walls
        for offset, is_wrong in ((104.0, False), (110.0, True)):
            far = lambda at: [(at.middle(5, -20), 14.0), (at.middle(5), offset), (at.before(6, 330), offset), (at.before(6, 300), 14.0)]
            layout.walls = lambda at: {**walls(at), RIGHT: sorted(walls(at)[RIGHT] + far(at))}
            self.assertEqual("lies on the one at" in self.errors(), is_wrong)

    def test_too_much_banking(self):
        self.corner(2).features["bank"] = 9
        errors = self.errors()
        self.assertRegex(errors, "Weiher is banked by 9")
        self.assertRegex(errors, "banking changes too fast")

    def test_a_wall_in_the_gravel(self):
        self.left_walls(lambda offset: min(offset, 25))
        self.assertRegex(self.errors(), "run-off at .* ends")

    def test_a_wall_beyond_the_middle_of_a_bend(self):
        self.left_walls(lambda offset: max(offset, 45))
        errors = self.errors()
        self.assertRegex(errors, "past the corner's centre")
        self.assertRegex(errors, "another stretch is as near")

    def test_trees_on_the_track(self):
        trees = layout.trees
        layout.trees = lambda at: trees(at) + [(at.after(13, 0), at.before(14, 0), RIGHT, 25.0, 170.0, 0.02)]
        self.assertRegex(self.errors(), "forest .* stands on the stretch")

    def test_a_hill(self):
        heights = layout.heights
        layout.heights = lambda at: [(s, 5 * z) for s, z in heights(at)]
        errors = self.errors()
        self.assertRegex(errors, "the height varies")
        self.assertRegex(errors, "the steepest slope")

    def test_the_layout_in_the_hills(self):
        self.assertEqual(self.errors(hills), "")

    def test_what_only_hills_can_do(self):
        heights = hills.heights
        # The ridge 12 m higher, for a sharper crest, and so is Hang, for a steep bank down to the valley.
        hills.heights = lambda at: [(s, z + 12 * (z in (44.0, 3.0))) for s, z in heights(at)]
        errors = self.errors(hills)
        self.assertRegex(errors, "the crest at .* has a radius of")
        self.assertRegex(errors, "the ground at .* has a slope of")

    def test_bumps_that_jump_or_go_back(self):
        bumps = layout.bumps
        layout.bumps = lambda at: [*bumps(at), (at.after(15, 110), 0.9), (at.after(15, 105), 0.9)]
        errors = self.errors()
        self.assertRegex(errors, "the bumps change too fast after .* near Heimkehr")
        self.assertRegex(errors, "the places of the bumps aren't in order at .* near Heimkehr")

    def test_no_room_for_pits(self):
        heights, stands = hills.heights, hills.stands
        # A hump in the start straight beside the garages, and a stand where the paddock would be.
        hills.heights = lambda at: sorted([*heights(at), (100.0, 4.0)])
        hills.stands = lambda at: [*stands(at), (20.0, 80.0, LEFT, 45.0, 10.0, 8.0)]
        errors = self.errors(hills)
        self.assertRegex(errors, "the pits at .* above or below the road")
        self.assertRegex(errors, "a stand at .* is in the room for pits")

    def test_a_forest_of_another_stretch_in_the_pits(self):
        trees = hills.trees
        # Beside Hohlweg, which comes near the paddock.
        hills.trees = lambda at: [*trees(at), (3928.0, 3948.0, LEFT, 85.0, 12.0, 0.02)]
        self.assertRegex(self.errors(hills), "a forest at 39.. m is in the room for pits")

    def test_the_street(self):
        self.assertEqual(self.errors(street), "")

    def test_a_wall_on_the_kerb(self):
        # Steps as wide as beside a circuit stand on the road where a wall begins to stand back.
        street.TARGETS = copy.copy(street.TARGETS)
        street.TARGETS.wall_step = 3.0
        self.assertRegex(self.errors(street), "a row of the wall at .* near Kornmarkt, stands on the road or its kerb")

    def test_grass_in_the_town(self):
        ground = street.ground
        street.ground = lambda at: ground(at)[1:]
        self.assertRegex(self.errors(street), "the asphalt at .* ends .* before the wall")

    def test_a_corner_that_comes_too_suddenly(self):
        street.ELEMENTS = copy.deepcopy(street.ELEMENTS)
        next(e for e in street.ELEMENTS if isinstance(e, Corner) and e.number == 1).eases[0] /= 2
        circuit = Circuit(street)
        lap = track.laps(circuit, {"roadster": CAR})["roadster"]
        self.assertRegex("\n".join(check.driving_errors(circuit, lap, 600)), "the curvature at 1.. m changes too fast")

    def test_no_run_off(self):
        self.left_walls(lambda offset: 14.0)
        circuit = Circuit(layout)
        lap = track.laps(circuit, {"roadster": CAR})["roadster"]
        errors = "\n".join(check.crash_errors(circuit, check.run_off(circuit, lap), "roadster"))
        self.assertRegex(errors, "the roadster hits the wall after")

    def test_each_apex_has_its_kerb(self):
        circuit = Circuit(layout)
        lap = track.laps(circuit, {"roadster": CAR})["roadster"]
        for corner in circuit.corners:
            inside = [i for i, s in enumerate(circuit.stations) if corner.start <= s <= corner.end]
            i = max(inside, key=lambda i: lap.offsets[i] * corner.side)
            self.assertGreater(lap.offsets[i] * corner.side, circuit.half_width(circuit.stations[i]) - 1.5, corner.name)
            self.assertTrue(circuit.kerb_at(circuit.stations[i], corner.side), corner.name)

    def test_where_the_ribs_are(self):
        # On every exit, and inside the medium corners. Two kerbs of the same shape may have become one.
        inside = {"Weiher", "Försterei", "Holzplatz", "Stadiontor", "Kanzel", "Heimkehr"}
        ribbed = 0
        for row in Circuit(layout).kerbs:
            names = [part.rsplit(", ", 1) for part in row[7].split(" and ")]
            has_ribs = any(place == "exit" or (place == "apex" and name in inside) for name, place in names)
            self.assertEqual(row[5:7], (0.008, 0.45) if has_ribs else (0.0, 0.0), row[7])
            ribbed += has_ribs
        self.assertEqual((len(Circuit(layout).kerbs), ribbed), (37, 18))


OVAL = [(-400, -90, 60), (400, -90, 60), (400, 90, 60), (-400, 90, 60)]


class Plans(unittest.TestCase):
    def refused(self, words, points):
        with self.assertRaisesRegex(LayoutError, words):
            Circuit(Plan("Oval", 12, points))

    def test_an_oval_is_a_layout_without_mistakes(self):
        plan = Plan("Oval", 12, OVAL)
        circuit = Circuit(plan)
        self.assertEqual(check.layout_errors(circuit), [])
        self.assertEqual([corner.radius for corner in circuit.corners], [60] * 4)
        # Four corners cut off less than the way round the four points has.
        self.assertTrue(0.9 * 1960 < circuit.length < 1960)
        # The start line is on the first of the two long straights, and corner 1 at its end.
        self.assertAlmostEqual(plan.origin[1], -90, 6)
        self.assertEqual(plan.first, 1)

    def test_its_asphalt_has_bumps_all_around(self):
        text = track.file_text(Circuit(Plan("Oval", 12, OVAL)))[0]
        self.assertRegex(text, r"\[bumps\]\n#.*\npattern = 4\ncolumns = distance, strength\n0, 0\.3 .*\n\n")

    def test_it_drives_the_way_the_points_go(self):
        self.assertTrue(all(corner.side == LEFT for corner in Circuit(Plan("Oval", 12, OVAL)).corners))
        self.assertTrue(all(corner.side == RIGHT for corner in Circuit(Plan("Oval", 12, OVAL[::-1])).corners))

    def test_a_radius_without_room_gets_smaller(self):
        radii = [corner.radius for corner in Circuit(Plan("Oval", 12, [(x, y, 500) for x, y, _ in OVAL])).corners]
        self.assertTrue(all(LEAST_RADIUS < radius < 90 for radius in radii), radii)

    def test_what_makes_no_lap(self):
        self.refused("at least 3 corners", OVAL[:2])
        self.refused("corners 1 and 2 are at the same place", OVAL[:1] + OVAL)
        self.refused("corner 2 hardly turns", [OVAL[0], (0, -91, 60), *OVAL[1:]])
        self.refused("corner 2 turns too far", [OVAL[0], (400, -90, 60), (-400, 90, 60)])
        self.refused("corners 2 and 3 are too close together", [(-400, -20, 60), (400, -20, 60), (400, 20, 60), (-400, 20, 60)])
        self.refused("crosses itself", [OVAL[0], OVAL[2], OVAL[1], OVAL[3]])
        self.refused("start line needs a straight of 80 m", [(0, 0, 40), (100, 0, 40), (100, 100, 40), (0, 100, 40)])

    def test_a_corner_has_the_camber_that_it_was_given(self):
        def leans(cambers):
            circuit = Circuit(Plan("Oval", 12, [(*point, *camber) for point, camber in zip(OVAL, cambers)]))
            self.assertEqual(check.layout_errors(circuit), [])
            return [math.degrees(circuit.profile.at(corner.middle)[1]) for corner in circuit.line.corners]

        usual = leans([()] * 4)
        self.assertEqual(usual, [usual[0]] * 4)
        # The corners begin with point 1.
        inwards = math.copysign(1, usual[0])
        for lean, wanted in zip(leans([(), (15.0,), (-5.0,), (0.0,)]), [15, -5, 0, abs(usual[0])]):
            self.assertAlmostEqual(lean, inwards * wanted, delta=0.05)

    def test_the_road_leans_over_slowly(self):
        # At corners as tight as these, cars took off when only the easing curves took the camber up and down.
        circuit = Circuit(Plan("Oval", 12, [(x, y, 25, 15.0) for x, y, _ in OVAL]))
        self.assertEqual(check.layout_errors(circuit), [])
        self.assertLess(self.fall(circuit), 5)
        self.assertEqual([corner.features["bank"] for corner in circuit.corners], [15.0] * 4)

    def fall(self, circuit):
        """How fast the road's edges fall away below the quickest car at most, in m/s^2."""
        speeds = track.laps(circuit, {"gt3": Car(read_car(track.car_file("gt3")))})["gt3"].speed
        step = circuit.length / len(speeds)
        most = 0.0
        for i, speed in enumerate(speeds):
            for side in (LEFT, RIGHT):
                heights = [circuit.heights.at((i + k) * step)[0] + side * 6 * math.tan(circuit.profile.at((i + k) * step)[1]) for k in (-2, 0, 2)]
                most = max(most, (2 * heights[1] - heights[0] - heights[2]) / (2 * step) ** 2 * speed ** 2)
        return most

    def test_a_camber_without_room_gets_smaller(self):
        # Two corners in opposite directions with little between them.
        points = [(-400, -90, 60), (100, -90, 30, 15.0), (100, 0, 30, 15.0), (400, 0, 60), (400, 200, 60), (-400, 200, 60)]
        circuit = Circuit(Plan("Oval", 12, points))
        self.assertEqual(check.layout_errors(circuit), [])
        banks = [circuit.corners[i].features["bank"] for i in (1, 2)]
        self.assertTrue(all(0 < bank < 15 for bank in banks), banks)
        self.assertLess(self.fall(circuit), 5)

    def test_a_camber_has_limits(self):
        for camber in (-5.5, 15.5, 90.0, math.nan):
            self.refused("the camber of corner 2 has to be from -5 to 15 degrees", [OVAL[0], (*OVAL[1], camber), *OVAL[2:]])
        self.refused("a camber is made inside the turn, outside it or on both sides", [OVAL[0], (*OVAL[1], 5.0, 2), *OVAL[2:]])

    def test_one_edge_stays_where_it_was(self):
        for camber in (8.0, 0.0, -4.0, None):
            circuit = Circuit(Plan("Oval", 12, [OVAL[0], (*OVAL[1], camber, INSIDE), (*OVAL[2], camber, OUTSIDE), (*OVAL[3], camber)]))
            self.assertEqual(check.layout_errors(circuit), [])
            edges = []
            # The corners begin with point 1.
            for corner in circuit.corners:
                middle, lean = circuit.heights.at(corner.middle)[0], circuit.profile.at(corner.middle)[1]
                # The right one, which is outside, and the left one.
                edges.append((middle - 6 * math.tan(lean), middle + 6 * math.tan(lean)))
            # A straight leans 6 * tan(CROSSFALL) to the inside too, so that this is how high the edges are before the corner.
            high = 6 * math.tan(math.radians(CROSSFALL))
            self.assertAlmostEqual(edges[0][0], high, delta=0.02)
            self.assertAlmostEqual(edges[1][1], -high, delta=0.02)
            self.assertAlmostEqual(sum(edges[2]), 0, delta=0.02)
            if camber is not None:
                for outside, inside in edges[:3]:
                    self.assertAlmostEqual(outside - inside, 12 * math.tan(math.radians(camber)), delta=0.03)

    def test_no_car_takes_off_where_one_edge_makes_the_camber(self):
        tight = [(x, y, 25, 15.0) for x, y, _ in OVAL]
        opposite = [(-400, -90, 60), (100, -90, 30, 15.0), (100, 0, 30, 15.0), (400, 0, 60), (400, 200, 60), (-400, 200, 60)]
        for points in (tight, opposite):
            for places in ((INSIDE, INSIDE), (OUTSIDE, OUTSIDE), (INSIDE, OUTSIDE)):
                placed = [(*point, places[i % 2]) if len(point) > 3 else point for i, point in enumerate(points)]
                circuit = Circuit(Plan("Oval", 12, placed))
                self.assertEqual(check.layout_errors(circuit), [])
                self.assertLess(self.fall(circuit), 5)


class Hills(unittest.TestCase):
    def circuit(self, *hills):
        return Circuit(Plan("Oval", 12, OVAL, hills))

    def test_the_road_is_where_the_hills_are(self):
        # Point 1 is corner 1, at the end of the first straight.
        hills = [(0, 0.5, 2.0), (1, 0.0, -4.0), (2, 0.5, 9.0)]
        circuit = self.circuit(*hills)
        line = circuit.line
        middles = circuit.layout.middles(line)
        self.assertAlmostEqual(middles[1], line.corners[0].middle)
        for i, share, height in hills:
            s = middles[i] + share * ((middles[(i + 1) % 4] - middles[i]) % line.length)
            self.assertAlmostEqual(circuit.heights.at(s)[0], height, delta=0.02)

    def test_it_stays_between_the_heights_that_were_asked_for(self):
        # A spline through these four alone goes 6 m too low and 42 m too high.
        rows = [(0.0, 0.0), (500.0, 0.0), (600.0, 8.0), (3600.0, 8.0)]
        made = [Heights(gentle(rows, 4000.0), 4000.0).at(s)[0] for s in range(0, 4000, 5)]
        self.assertTrue(-0.05 < min(made) and max(made) < 8.05, (min(made), max(made)))
        self.assertGreater(max(Heights(rows, 4000.0).at(s)[0] for s in range(0, 4000, 5)), 40)

    def test_without_two_heights_it_is_level(self):
        for hills, height in (((), 0), ([(2, 0.3, 7.0)], 7), ([(2, 0.3, 7.0), (0, 0.1, 7.0)], 7)):
            circuit = self.circuit(*hills)
            self.assertEqual({round(circuit.heights.at(s)[0], 9) for s in circuit.stations}, {height})
            self.assertEqual(check.layout_errors(circuit), [])

    def test_hills_beside_the_start_line(self):
        line = self.circuit().line
        middles = self.circuit().layout.middles(line)
        share = (line.length - middles[0]) / ((middles[1] - middles[0]) % line.length)
        for beside in (-0.001, 0, 0.001):
            circuit = self.circuit((0, share + beside, 3.0), (2, 0.5, 0.0))
            self.assertAlmostEqual(circuit.heights.at(0)[0], 3, delta=0.02)
            self.assertEqual(check.layout_errors(circuit), [])

    def test_two_hills_at_one_place(self):
        self.assertEqual(max(height for _, height in Plan("Oval", 12, OVAL, [(0, 0.5, 3), (0, 0.5, 5), (2, 0, 0)]).heights(self.circuit().at)), 5)

    def test_what_is_too_steep_or_too_sharp(self):
        self.assertEqual(check.layout_errors(self.circuit((0, 0.5, 0), (2, 0.5, 20))), [])
        self.assertRegex(check.layout_errors(self.circuit((0, 0.4, 0), (0, 0.5, 20)))[0], r"the steepest slope is \d+\.\d%, at \d+ m, and 17% is allowed")
        bump = "\n".join(check.layout_errors(self.circuit((0, 0.5, 0), (0, 0.515, 1), (0, 0.53, 0))))
        self.assertRegex(bump, r"the crest at \d+ m has a radius of \d+ m, and it needs 40 m")


class Props(unittest.TestCase):
    BENT = [(-500, -200, 90), (500, -200, 60), (500, 200, 120), (100, 120, 40), (-500, 250, 50)]

    def land(self, points):
        circuit = Circuit(Plan("Oval", 12, points))
        return Land(circuit, circuit.layout.middles(circuit.line))

    def test_what_the_tool_thinks_of(self):
        for points in (OVAL, self.BENT):
            land = self.land(points)
            for seed in range(4):
                rows = land.proposal(seed)
                self.assertEqual(rows, land.proposal(seed))
                self.assertLessEqual({"stand", "pits", "forest", "marshal", "tyres"}, {row["kind"] for row in rows})
                self.assertEqual([it["why"] for it in land.placed(rows)], [None] * len(rows))
                placed = Placed(land, rows)
                self.assertEqual(placed.left_out, 0)
                self.assertLessEqual(max(len(part) for _, part in placed.sections.values()), MOST_ROWS)
                land.circuit.stands = placed.stands
                self.assertEqual(check.layout_errors(land.circuit), [])
        self.assertNotEqual(land.proposal(0), land.proposal(1))

    def test_a_prop_goes_where_it_was_dragged(self):
        land = self.land(self.BENT)
        for kind in KINDS:
            prop = land.new(kind, 300.0, LEFT)
            for s, side, offset in ((700.0, RIGHT, 75.0), (1500.0, LEFT, 45.0)):
                x, y = land.circuit.line.beside(s, side * offset)
                moved = land.moved(prop, x, y)
                self.assertEqual({**moved, "side": LEFT} | {key: prop[key] for key in ("corner", "share", "gap") if key in prop}, prop)
                self.assertAlmostEqual(land.where(moved), s, delta=1.5)
                if "gap" in prop:
                    self.assertEqual(moved["side"], side)
                    self.assertLess(math.dist(land.seen(moved)["at"], (x, y)), 4)

    def test_it_stays_by_its_road(self):
        # The third corner is somewhere else, and the first straight is as it was.
        before, after = self.land(self.BENT), self.land([*self.BENT[:2], (560, 260, 100), *self.BENT[3:]])
        prop = before.new("stand", before.where({"corner": 0, "share": 0.4}), RIGHT)
        self.assertEqual(prop["corner"], 0)
        places = [before.seen(prop)["at"], after.seen(prop)["at"]]
        on_map = [(x + land.circuit.layout.origin[0], y + land.circuit.layout.origin[1]) for land, (x, y) in zip((before, after), places)]
        self.assertLess(math.dist(*on_map), 5)

    def test_what_has_no_room(self):
        land = self.land(OVAL)
        stand, church = land.new("stand", 300.0, RIGHT), land.new("church", 300.0, RIGHT, gap=5)
        seen = land.placed([stand, church])
        self.assertEqual([it["why"] for it in seen], [None, "it is in the way of: grandstand"])
        self.assertEqual(Placed(land, [stand, church]).left_out, 1)
        # The other straight is 180 m away.
        self.assertIn("another piece of the road", land.placed([land.new("stand", 0.0, LEFT, gap=145)])[0]["why"])
        # Trees make room for all that comes later.
        wood = land.new("forest", 300.0, RIGHT)
        alone, both = (land.placed(rows)[0]["trees"] for rows in ([wood], [wood, stand]))
        self.assertLess(len(both), len(alone))
        self.assertTrue(both)

    def test_forests_grow_together(self):
        def ends(rows):
            return [row[:2] for row in sorted(Placed(land, rows).sections["trees"][1])]

        land = self.land(OVAL)
        woods = [land.new("forest", s, RIGHT, long=100, deep=deep, gap=gap) for s, deep, gap in ((200.0, 30, 8), (340.0, 60, 20))]
        rows = ends(woods)
        self.assertAlmostEqual(rows[0][0], 150, delta=1)
        self.assertAlmostEqual(rows[-1][1], 390, delta=1)
        for (_, end), (start, _) in zip(rows, rows[1:]):
            self.assertAlmostEqual(end, start, delta=0.01)
        # Neither over a house that is between them, nor from far away.
        for more in ([woods[0], land.new("town", 270.0, RIGHT, long=30), woods[1]], [woods[0], land.new("forest", 400.0, RIGHT, long=100)]):
            self.assertFalse(any(start < 270 < end for start, end in ends(more)))

    def test_the_game_plants_as_many_trees(self):
        for long, deep, density in ((10, 30, 0.015), (95, 41, 0.011), (400, 20, 0.004), (60, 60, 0.03)):
            self.assertAlmostEqual(planted(long, deep, density_for(long, deep, density)), long * deep * density, delta=1.5 + 0.1 * long * deep * density)


class Sketches(unittest.TestCase):
    def test_straights_that_meet_in_points(self):
        stroke = [(-300, -200), (300, -200), (300, 200), (-300, 200)]
        corners = corners_of(stroke)
        self.assertEqual(len(corners), 4)
        for x, y, _ in corners:
            self.assertLess(min(math.dist((x, y), place) for place in stroke), 3)

    def test_the_radius_of_an_arc(self):
        arcs = [(sx, sy, turn) for turn, (sx, sy) in enumerate([(1, -1), (1, 1), (-1, 1), (-1, -1)])]
        stroke = [(300 * sx + 100 * math.cos(math.radians(90 * turn - 90 + a)), 200 * sy + 100 * math.sin(math.radians(90 * turn - 90 + a)))
                  for sx, sy, turn in arcs for a in range(0, 91, 5)]
        corners = corners_of(stroke)
        self.assertEqual(len(corners), 4)
        for *_, radius in corners:
            self.assertAlmostEqual(radius, 100, delta=10)

    def test_a_drawn_track_is_near_what_was_drawn(self):
        for module in (layout, hills, street):
            line = Circuit(module).line
            # A hand shakes by a few metres.
            stroke = [line.beside(s, 3 * math.sin(s / 17)) for s in range(0, int(line.length), 10)]
            plan = Plan("Drawn", 12, corners_of(stroke))
            circuit = Circuit(plan)
            self.assertEqual(check.layout_errors(circuit), [])
            made = [(x + plan.origin[0], y + plan.origin[1]) for x, y, *_ in map(circuit.line.at, circuit.stations)]
            far = [min(math.dist(place, other) for other in made) for place in stroke]
            self.assertLess(sum(far) / len(far), 15, module.NAME)

    def test_a_hairpin_gets_two_corners(self):
        corners = corners_of([(-400, -30), (400, -30), (430, 0), (400, 30), (-400, 30), (-430, 0)])
        self.assertEqual(len(corners), 4)
        self.assertEqual(check.layout_errors(Circuit(Plan("Hairpins", 12, corners))), [])

    def test_what_is_no_loop(self):
        for stroke in ([], [(0, 0)], [(0, 0), (0, 0)]):
            with self.assertRaisesRegex(LayoutError, "draw a loop"):
                corners_of(stroke)


class Maker(unittest.TestCase):
    ASKED = {"name": "Mein Öl", "width": 12, "points": OVAL, "hills": [[0, 0.5, 0], [2, 0.5, 12.5]]}

    def setUp(self):
        self.server = ThreadingHTTPServer(("127.0.0.1", 0), maker.Handler)
        self.addCleanup(self.server.server_close)
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.server.folders = maker.Folders(Path(folder.name) / "made", Path(folder.name) / "player")
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        self.addCleanup(self.server.shutdown)
        # As with a built game, but nobody practises.
        for name, instead in (("LAP", Path(__file__)), ("GAME", Path(__file__)), ("practise", self.practise)):
            patch = mock.patch.object(maker, name, instead)
            patch.start()
            self.addCleanup(patch.stop)

    @staticmethod
    def practise(path, car):
        maker.line_file(path, car).write_text(f"a line of the {car.stem}", encoding="utf-8")

    def ask(self, method, path, asked=None, **headers):
        connection = http.client.HTTPConnection("127.0.0.1", self.server.server_port)
        self.addCleanup(connection.close)
        connection.request(method, path, None if asked is None else json.dumps(asked), {name.replace("_", "-"): value for name, value in headers.items()})
        response = connection.getresponse()
        return response.status, response.read()

    def answer(self, path, **changes):
        status, body = self.ask("POST", path, self.ASKED | changes, Content_Type="application/json")
        self.assertEqual(status, 200)
        return json.loads(body)

    def test_the_page_and_its_answers(self):
        self.assertIn(b"Track maker", self.ask("GET", "/")[1])
        self.assertIn(b"class Model", self.ask("GET", "/model.js")[1])
        self.assertEqual(self.ask("GET", "/maker.py")[0], 404)
        self.assertEqual(len(self.answer("/sketch", stroke=[[x, y] for x, y, _ in OVAL])["points"]), 4)
        shape = self.answer("/shape")
        self.assertEqual((len(shape["radii"]), len(shape["edges"]), shape["first"]), (4, 2, 1))
        self.assertAlmostEqual(max(height for *_, height in shape["road"]), 12.5, delta=0.02)
        self.assertEqual((len(shape["middles"]), shape["steep"]), (4, []))
        self.assertEqual(self.answer("/examine"), self.answer("/examine") | {"errors": [], "flying": []})
        self.assertTrue(self.answer("/shape", hills=[[0, 0.4, 0], [0, 0.5, 20]])["steep"])
        self.assertTrue(self.answer("/examine", hills=[[0, 0.6, 0], [0, 0.7, 7], [0, 0.8, 0]])["flying"])
        self.assertIn("at least 3 corners", self.answer("/shape", points=OVAL[:2], hills=[])["error"])

    def test_a_drawing_is_kept(self):
        self.assertEqual(self.answer("/drawings"), {"drawings": []})
        path = Path(self.answer("/save")["drawing"])
        self.assertEqual((path.name, path.parent), ("mein-oel.drawing", self.server.folders.made))
        self.assertEqual(json.loads(path.read_text(encoding="utf-8")), json.loads(json.dumps(self.ASKED)))
        # The tool thinks of the props.
        self.assertEqual(self.answer("/drawings"), {"drawings": [json.loads(json.dumps(self.ASKED | {"props": None}))]})
        # Also one that makes no track yet. What else is in the folder isn't one.
        self.answer("/save", name="Anfang", points=OVAL[:1], hills=[])
        (self.server.folders.made / "other.drawing").write_text("{}", encoding="utf-8")
        with contextlib.redirect_stderr(io.StringIO()) as said:
            self.assertEqual([drawing["name"] for drawing in self.answer("/drawings")["drawings"]], ["Anfang", "Mein Öl"])
        self.assertIn("other.drawing holds no drawing", said.getvalue())

    def test_the_files_have_the_heights(self):
        path = Path(self.answer("/create")["track"])
        rows = path.read_text(encoding="utf-8").split("[centreline]")[1].split("[profile]")[0].splitlines()
        heights = [float(row.split(",")[2]) for row in rows if row[:1] in "-0123456789" and row.count(",") == 2]
        self.assertGreater(len(heights), 300)
        self.assertAlmostEqual(min(heights), 0, delta=0.02)
        self.assertAlmostEqual(max(heights), 12.5, delta=0.02)

    def test_a_created_track_goes_into_the_games_list(self):
        self.answer("/create", hills=[])
        path = Path(self.answer("/create")["track"])
        self.assertEqual(path, self.server.folders.player / "tracks/mein-oel/mein-oel.track")
        lines = [f"mein-oel.{car}.line" for car in ("gt3", "roadster", "touring")]
        self.assertEqual({file.name for file in path.parent.iterdir()}, {"mein-oel.track", "mein-oel.scene", *lines})
        made = self.server.folders.made
        self.assertEqual({file.name for file in made.iterdir()}, {"mein-oel.drawing"} | {file.name for file in path.parent.iterdir()})
        self.assertTrue(all(file.read_bytes() == (made / file.name).read_bytes() for file in path.parent.iterdir()))

    def test_only_a_created_track_is_opened_and_shared(self):
        self.assertFalse(self.answer("/examine")["is_made"])
        self.assertIn("isn't created yet", self.answer("/share")["error"])
        self.answer("/create")
        self.assertTrue(self.answer("/examine")["is_made"])
        with mock.patch.object(maker.subprocess, "Popen") as opened:
            self.assertEqual(self.answer("/race"), {})
            self.assertIn("has changed since", self.answer("/race", width=13)["error"])
        opened.assert_called_once_with([maker.GAME, "--track", self.server.folders.player / "tracks/mein-oel/mein-oel.track"])
        self.assertFalse(self.answer("/examine", width=13)["is_made"])
        self.assertIn("has changed since", self.answer("/share", width=13)["error"])
        # One line is missing, as after a driver who found no way round.
        (self.server.folders.made / "mein-oel.gt3.line").unlink()
        self.assertFalse(self.answer("/examine")["is_made"])

    def test_a_track_of_somebody_else_is_replaced_only_on_demand(self):
        theirs = self.server.folders.player / "tracks/mein-oel/mein-oel.track"
        theirs.parent.mkdir(parents=True)
        theirs.write_text("a friend's", encoding="utf-8")
        self.assertEqual(self.answer("/create"), {"taken": str(theirs.parent)})
        self.assertEqual((theirs.read_text(encoding="utf-8"), self.server.folders.made.exists()), ("a friend's", False))
        self.assertEqual(self.answer("/create", replace=True), {"track": str(theirs)})
        # From here on it is this one's older version.
        self.assertEqual(self.answer("/create", width=13), {"track": str(theirs)})
        theirs.write_text("a friend's", encoding="utf-8")
        with mock.patch.object(maker.subprocess, "Popen") as opened:
            self.answer("/race", width=13)
        opened.assert_called_once_with([maker.GAME, "--track", self.server.folders.made / "mein-oel.track"])
        self.assertEqual(theirs.read_text(encoding="utf-8"), "a friend's")

    def test_the_game_hears_of_a_track_that_is_ready(self):
        note = self.server.folders.player / "new-track.txt"
        self.answer("/create")
        self.assertFalse(note.exists() or self.answer("/kinds")["has_game"])
        self.server.folders = self.server.folders._replace(has_game=True)
        self.assertTrue(self.answer("/kinds")["has_game"])
        self.answer("/save")
        self.assertFalse(note.exists())
        # Whether the drivers practise again or not.
        for width in (12, 13):
            self.answer("/create", width=width)
            self.assertEqual(note.read_text(encoding="utf-8"), "mein-oel")
            note.unlink()

    def test_it_works_while_the_game_says_nothing(self):
        folder = self.server.folders.player
        command = [sys.executable, maker.__file__, "--game", "--no-browser", "--port", "0", "--player", folder, "--out", folder / "drawings"]
        with subprocess.Popen(command, stdin=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as program:
            # It ends by itself once this closes its input, but a test that fails mustn't wait for that.
            late = threading.Timer(60, program.kill)
            late.start()
            self.addCleanup(late.cancel)
            port = int(program.stderr.readline().split("127.0.0.1:")[1].split("/")[0])
            with mock.patch.object(self.server, "server_port", port):
                self.assertEqual(self.answer("/examine")["errors"], [])
            program.stdin.close()
            self.assertEqual(program.wait(), 0)

    def test_it_ends_with_the_game(self):
        shown = []
        maker.follow_game(self.server, io.StringIO("\n\n"), lambda: shown.append(True))
        self.assertEqual(len(shown), 2)
        with self.assertRaises(OSError):
            self.server.server_close()
            self.ask("GET", "/")

    def test_the_page_for_the_game_keeps_its_address(self):
        options = mock.Mock(game=True, port=0)
        with socket.socket() as free:
            free.bind(("127.0.0.1", 0))
            port = free.getsockname()[1]
        with mock.patch.object(maker, "PORT", port), maker.opened(options) as first, maker.opened(options) as second:
            self.assertEqual(first.server_port, port)
            self.assertNotEqual(second.server_port, port)

    def test_a_track_cant_have_the_name_of_one_of_the_game(self):
        self.assertIn("track of its own with this name", self.answer("/create", name="Falkenbruch")["error"])

    def test_the_page_hears_of_a_file_that_cant_be_written(self):
        (self.server.folders.made / "mein-oel.drawing").mkdir(parents=True)
        self.assertIn("can't be read or written", self.answer("/save")["error"])
        with contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(self.answer("/drawings"), {"drawings": []})

    def test_the_zip_has_all_that_others_need(self):
        self.answer("/create")
        answer = self.answer("/share")
        self.assertEqual(answer["file"], "mein-oel.zip")
        with zipfile.ZipFile(io.BytesIO(base64.b64decode(answer["zip"]))) as pack:
            files = {name: pack.read(name) for name in pack.namelist()}
        text = files.pop("mein-oel/READ ME.txt").decode("utf-8-sig")
        self.assertTrue(text.startswith("Mein Öl, a track for Trailbrake\r\n"))
        self.assertIn("track = mein-oel.track\r\n", text)
        self.assertIn("%LOCALAPPDATA%\\Trailbrake\\tracks\r\n", text)
        game = self.server.folders.player / "tracks"
        self.assertEqual(files, {f"mein-oel/{file.name}": file.read_bytes() for file in (game / "mein-oel").iterdir()})

    def test_the_page_gets_the_ground_of_the_game(self):
        asked = {"name": "Oval", "width": 12, "points": [OVAL[0], [*OVAL[1], 15], *OVAL[2:]], "hills": [[0, 0.5, 0], [2, 0.5, 12.5]]}
        shape, plan = maker.shape(asked, None), maker.plan_of(asked)
        ground = Ground(Circuit(plan))
        spots = [(x + plan.origin[0], y + plan.origin[1], z, weight) for x, y, z, weight in (*((*sample, 1) for sample in ground.samples), *ground.edges)]
        self.assertGreater(len(ground.edges), 0)
        self.assertEqual(len(shape["spots"]), len(spots))
        for got, wanted in zip(shape["spots"], spots):
            for a, b in zip(got, wanted):
                self.assertAlmostEqual(a, b, delta=0.01)
        for got, side in zip(shape["runs"], (LEFT, RIGHT)):
            self.assertEqual(got, [round(run, 2) for run in ground.runs[side]])

    def test_the_page_gets_the_cambers(self):
        points = [OVAL[0], [*OVAL[1], 15], [*OVAL[2], -5], OVAL[3]]
        shape, usual = self.answer("/shape", points=points, hills=[]), self.answer("/shape", hills=[])
        self.assertEqual(shape["cambers"][:2], [15, -5])
        self.assertEqual(shape["cambers"][2:], usual["cambers"][2:])
        self.assertEqual((max(shape["leans"]), min(shape["leans"])), (15, -5))
        self.assertEqual(len(shape["leans"]), len(shape["road"]))
        self.assertEqual(len(shape["tilts"]), len(shape["road"]))
        # The oval turns to the left, so that its left edge is the lower one where it leans into the turn.
        for middle in shape["middles"]:
            i = round(middle / shape["length"] * len(shape["road"]))
            self.assertAlmostEqual(shape["tilts"][i], -shape["leans"][i], delta=0.1)
        self.assertEqual(shape["turns"], [LEFT] * 4)
        self.assertIn("from -5 to 15 degrees", self.answer("/shape", points=[OVAL[0], [*OVAL[1], 16], *OVAL[2:]])["error"])
        self.answer("/save", points=points)
        self.assertEqual(self.answer("/drawings")["drawings"][0]["points"], json.loads(json.dumps(points)))

    def test_the_page_gets_the_places_of_the_cambers(self):
        points = [[*OVAL[0], 10, 1], [*OVAL[1], None, -1], *OVAL[2:]]
        shape, usual = self.answer("/shape", points=points, hills=[]), self.answer("/shape", hills=[])
        # The lap begins with point 1.
        self.assertEqual(shape["cambers"], [*usual["cambers"][:3], 10])
        self.assertEqual(set(usual["lifts"]), {0})
        # Without hills, all of the heights come from there.
        for (*_, height), lift in zip(shape["road"], shape["lifts"]):
            self.assertAlmostEqual(height, lift, delta=0.05)
        self.assertGreater(max(shape["lifts"]), 0.5)
        self.answer("/save", points=points)
        self.assertEqual(self.answer("/drawings")["drawings"][0]["points"], json.loads(json.dumps(points)))

    def test_the_page_gets_the_props(self):
        self.assertEqual(set(self.answer("/kinds")["kinds"]), set(KINDS))
        first = self.answer("/props")
        self.assertEqual(len(first["seen"]), len(first["props"]))
        self.assertNotEqual(self.answer("/props", idea=1)["props"], first["props"])
        self.assertEqual(self.answer("/props", props=[]), {"props": [], "seen": []})
        many = [{"kind": "marshal", "corner": i % 4, "share": i // 4 / 75, "side": side} for i in range(300) for side in (LEFT, RIGHT)]
        self.assertIn("too many marshals", self.answer("/examine", props=many)["error"])
        added = self.answer("/props", props=first["props"], add=["lighthouse", 0, 150])
        self.assertEqual((added["props"][:-1], added["props"][-1]["kind"]), (first["props"], "lighthouse"))
        self.assertLess(math.dist(added["seen"][-1]["at"], (0, 150)), 3)
        moved = self.answer("/props", props=added["props"], move=[len(first["props"]), 100, 160])
        self.assertLess(math.dist(moved["seen"][-1]["at"], (100, 160)), 3)
        self.assertEqual(moved["props"][:-1], first["props"])
        halves = [row | {"high": 1.7} for row in first["props"] if row["kind"] == "pits"]
        self.assertEqual([row["high"] for row in self.answer("/props", props=halves)["props"]], [2])
        self.assertIn("600 props at most", self.answer("/props", props=first["props"][:1] * 601)["error"])

    def test_a_drawing_keeps_its_props(self):
        self.answer("/save")
        self.assertIsNone(self.answer("/drawings")["drawings"][0]["props"])
        rows = self.answer("/props", add=["church", 0, 150])["props"]
        self.answer("/save", props=rows)
        self.assertEqual(self.answer("/drawings")["drawings"][0]["props"], rows)
        self.answer("/save", props=[])
        self.assertEqual(self.answer("/drawings")["drawings"][0]["props"], [])

    def test_other_trees_need_no_other_practice(self):
        rows = self.answer("/props")["props"]
        with mock.patch.object(maker, "practise", side_effect=self.practise) as practised:
            path = Path(self.answer("/create")["track"])
            self.assertEqual(practised.call_count, 3)
            text, scene = (path.with_suffix(suffix).read_text(encoding="utf-8") for suffix in (".track", ".scene"))
            self.assertIn("[trees]", scene)
            self.assertTrue(self.answer("/examine", props=rows)["is_made"])
            bare = [row for row in rows if row["kind"] != "forest"]
            self.assertFalse(self.answer("/examine", props=bare)["is_made"])
            self.answer("/create", props=bare)
            self.assertEqual(practised.call_count, 3)
            self.assertEqual(path.read_text(encoding="utf-8"), text)
            self.assertNotEqual(path.with_suffix(".scene").read_text(encoding="utf-8"), scene)
            # Grandstands are in the file that the drivers read.
            self.answer("/create", props=[])
            self.assertEqual(practised.call_count, 6)

    def test_other_sites_get_nothing(self):
        self.assertEqual(self.ask("GET", "/", Host="somewhere.example")[0], 404)
        self.assertEqual(self.ask("POST", "/create", self.ASKED, Content_Type="text/plain")[0], 404)
        self.assertEqual(self.ask("POST", "/create", self.ASKED, Content_Type="application/json", Host="somewhere.example")[0], 404)
        self.assertFalse(self.server.folders.made.exists() or self.server.folders.player.exists())

    def test_a_name_is_no_path(self):
        self.assertEqual(maker.track_file(Path("a"), "Mein Öl"), Path("a/mein-oel.track"))
        for name in ("", "../Oval", "Oval 2", "A" * 25, "Oval "):
            self.assertIn("a name has", self.answer("/shape", name=name)["error"])
            self.assertIn("a name has", self.answer("/save", name=name)["error"])
        self.assertFalse(self.server.folders.made.exists() or self.server.folders.player.exists())


def _run_one_test(test_id):
    suite = unittest.defaultTestLoader.loadTestsFromName(test_id, sys.modules[__name__])
    result = unittest.TestResult()
    suite.run(result)
    problems = [(label, str(case), trace) for label, items in (("ERROR", result.errors), ("FAIL", result.failures)) for case, trace in items]
    problems += [("UNEXPECTED SUCCESS", str(case), "") for case in result.unexpectedSuccesses]
    return test_id, result.testsRun, problems, len(result.skipped)


def _iter_test_ids(suite):
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            yield from _iter_test_ids(item)
        else:
            yield f"{type(item).__name__}.{item._testMethodName}"


def run_parallel():
    started = time.monotonic()
    ids = list(_iter_test_ids(unittest.defaultTestLoader.loadTestsFromModule(sys.modules[__name__])))
    # Submit heavy Mistakes tests first so the longest tests start immediately.
    ids.sort(key=lambda name: (0 if name.startswith("Mistakes.") else 1, name))
    workers = int(os.environ.get("TRACK_TEST_JOBS") or min(6, os.cpu_count() or 4))
    # Avoid nested ProcessPoolExecutor inside track.laps() so total workers stay bounded by `workers`.
    os.environ.setdefault("TRACK_LAP_JOBS", "1")
    ctx = multiprocessing.get_context("fork") if "fork" in multiprocessing.get_all_start_methods() else None
    total, skipped, all_problems = 0, 0, []
    with ProcessPoolExecutor(max_workers=max(1, min(workers, len(ids))), mp_context=ctx) as pool:
        for _, ran, problems, sk in pool.map(_run_one_test, ids):
            total += ran
            skipped += sk
            all_problems.extend(problems)
            sys.stderr.write(problems[0][0][0] if problems else ("s" if sk else "."))
            sys.stderr.flush()
    sys.stderr.write("\n")
    for label, case, trace in all_problems:
        sys.stderr.write(f"{'=' * 70}\n{label}: {case}\n{'-' * 70}\n{trace}\n")
    sys.stderr.write(f"{'-' * 70}\nRan {total} tests in {time.monotonic() - started:.3f}s\n\n")
    if all_problems:
        sys.stderr.write(f"FAILED (problems={len(all_problems)})\n")
        sys.exit(1)
    sys.stderr.write("OK" + (f" (skipped={skipped})" if skipped else "") + "\n")


if __name__ == "__main__":
    if len(sys.argv) > 1:
        unittest.main()
    else:
        run_parallel()
