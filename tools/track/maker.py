#!/usr/bin/python3 -I
"""Draws a track in the browser, for whoever wants one of their own.

    maker.py [--out FOLDER] [--player FOLDER] [--port N] [--no-browser] [--game]

It opens a page on which one draws a lap with the mouse. The page makes straights and corners of it, which can be pulled
about, and says what is wrong and how long a lap takes. Then the road can get heights, and single corners a camber.
Grandstands, houses, trees and all else beside the track come by themselves, and can be moved, changed and removed. Save
keeps the drawing as NAME.drawing in the folder, which is target/tracks if you name none, and the page can open it again.
Create also writes NAME.track and NAME.scene, and lets the computer's drivers practise there with each car. Then it copies
the track into the player's folder, where the game finds it for its list. Share packs all that others and a server need.

The game and the tool for the lines have to be built before: by tools/windows/build, or on Linux by
`tools/rbuild build //game //simlab/lap`. Only programs on this computer reach the page. Ctrl+C ends it.

The game starts it with --game, by "Draw a track" on its start screen. The game changes to a track that is created then. As
long as it runs, its standard input is open: each line there shows the page again, and its end is that of this program.
"""
import argparse
import base64
import copy
import io
import json
import math
import os
import re
import shutil
import subprocess
import sys
import threading
import webbrowser
import zipfile
from concurrent.futures import ThreadPoolExecutor
from functools import lru_cache
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import NamedTuple

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))

import check
import track
from circuit import SIDES, Circuit
from geometry import Heights, LayoutError
from ground import Ground
from lap import GRAVITY, Car, read_car
from plan import STEEPEST, Plan
from props import KINDS, Land, Placed, props_of
from sketch import corners_of

IS_WINDOWS = sys.platform == "win32"
# The game's package has it in the first place, and the repository in the other.
LAP = track.TOP / ("tools/lap.exe" if IS_WINDOWS else "tools/lap")
if not LAP.is_file():
    LAP = track.TOP / ("target/windows/tools/lap.exe" if IS_WINDOWS else "bazel-bin/simlab/lap/lap")
GAME = track.TOP / ("target/windows/Trailbrake/Trailbrake.exe" if IS_WINDOWS else "tools/play")
# What the browser gets, and from which file here.
PAGES = {"/": ("text/html", "maker.html"), "/model.js": ("text/javascript", "model.js")}
# What the gantry over the start has letters for, as in the comments of falkenbruch.scene.
NAME = re.compile("[A-Za-zÄÖÜäöü]([A-Za-zÄÖÜäöü ]{0,22}[A-Za-zÄÖÜäöü])?")
SPELLED = str.maketrans({"ä": "ae", "ö": "oe", "ü": "ue", " ": "-"})
MOST_ASKED = 1_000_000
# For the game. The browser keeps the present drawing for an address, so that stays the same if nothing else has it.
PORT = 47810
HOW_TO = """\
{name}, a track for Trailbrake

TO DRIVE ON IT

1. Unpack the zip.
2. Open the folder "tracks" of your game. If it isn't there, start the game once, or make it.
     Windows:  press the Windows key and R, and enter  %LOCALAPPDATA%\\Trailbrake\\tracks
     Linux:    ~/.local/share/trailbrake/tracks
     macOS:    ~/Library/Application Support/Trailbrake/tracks
3. Put the folder "{stem}" there, with all its files.
4. Start the game again. Its start screen has the track in its list, after those of the game.

A game without such a list is too old for that. It takes the track with the option  --track FILE

TO DRIVE ON IT TOGETHER

Everybody needs the track, as above, and the same version of the game. One of you starts the server, a download of its own:

1. Copy all files of the folder "{stem}" into the server's folder  content/tracks
2. Open  server.txt  there, and change the line with the track to  track = {stem}.track
3. Start the server. Its README.txt says how others reach it.
4. All choose Multiplayer in the game, and write the server's address there.
"""


class Folders(NamedTuple):
    """Where the drawings and the finished tracks are, and what the game knows as --data."""
    made: Path
    player: Path
    # The game has started this program, and waits for a track.
    has_game: bool = False


def usual_player():
    """The folder of the game that `race` opens."""
    if IS_WINDOWS:
        return Path(os.environ["LOCALAPPDATA"]) / "Trailbrake"
    return Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local/share") / "trailbrake-test-data"


def drawing_of(asked):
    """What a player has drawn, which need not make a track yet."""
    if not NAME.fullmatch(asked["name"]):
        raise LayoutError("a name has up to 24 letters, from A to Z and Ä, Ö and Ü, and spaces between them")
    # A corner has a camber only if it was given one, and then or without one an edge that makes it.
    points = [[float(x), float(y), float(radius), *(None if camber is None else float(camber) for camber in more[:1]), *map(int, more[1:2])]
              for x, y, radius, *more in asked["points"]]
    hills = [[range(len(points))[i], float(share), float(height)] for i, share, height in asked["hills"]]
    return {"name": asked["name"], "width": float(asked["width"]), "points": points, "hills": hills, "props": props_of(asked.get("props"), len(points))}


def plan_of(asked):
    drawing = drawing_of(asked)
    return Plan(*(drawing[key] for key in ("name", "width", "points", "hills")))


def finished(asked):
    """The circuit with its grandstands, the text about all that is only there for its looks, and how many props have no
    room."""
    plan, props = plan_of(asked), drawing_of(asked)["props"]
    circuit = Circuit(plan)
    land = Land(circuit, plan.middles(circuit.line))
    placed = Placed(land, land.proposal() if props is None else props)
    circuit.stands = placed.stands
    return circuit, placed.scene_text(asked["name"]), placed.left_out


@lru_cache(4)
def level_circuit(name, width, points):
    """Without heights. It takes most of the time, and stays the same while somebody pulls at a hill."""
    return Circuit(Plan(name, width, points))


@lru_cache(4)
def level_land(name, width, points):
    """The land of that one, which stays the same while somebody pulls at a prop, and what makes the map's coordinates."""
    plan = Plan(name, width, points)
    circuit = level_circuit(name, width, points)
    return Land(circuit, plan.middles(circuit.line)), plan.origin


def track_file(folder, name):
    return folder / f"{name.lower().translate(SPELLED)}.track"


def sketch(asked, _):
    """The corners of a line that was drawn."""
    return {"points": corners_of([tuple(map(float, place)) for place in asked["stroke"]])}


def shape(asked, _):
    """What the page draws, in the map's coordinates."""
    plan = plan_of(asked)
    circuit = level_circuit(plan.NAME, plan.width, tuple(map(tuple, drawing_of(asked)["points"])))
    heights, lifts = Heights(plan.heights(circuit.at), circuit.length), plan.lifts(circuit.line)
    rises = [heights.at(s) for s in circuit.stations]

    def beside(s, offset):
        x, y = circuit.line.beside(s, offset)
        return round(x + plan.origin[0], 2), round(y + plan.origin[1], 2)

    def edge(s, side):
        return beside(s, side * circuit.half_width(s))

    def lean(s):
        """In degrees, into the turn. Out of the turn it is below 0."""
        angle = math.degrees(circuit.profile.at(s)[1])

        def way_to(corner):
            return abs((s - corner.middle + circuit.length / 2) % circuit.length - circuit.length / 2) - (corner.end - corner.start) / 2

        corner = min(circuit.corners, key=way_to)
        if corner.features["bank"] < 0 and corner.side * angle > 0:
            return -round(abs(angle), 1)
        # A straight has no outside. It leans over to a corner's camber too.
        return round(abs(angle), 1)

    hilly = copy.copy(circuit)
    hilly.heights = heights
    ground = Ground(hilly)
    return {
        "length": circuit.length,
        "first": plan.first,
        # For each point, how far along the lap its corner is.
        "middles": plan.middles(circuit.line),
        # The road's middle at each station, all of them equally far apart, and the stations where it is too steep.
        "road": [(*beside(s, 0), round(rise[0], 3)) for s, rise in zip(circuit.stations, rises)],
        # How much of that comes from the cambers, and not from the hills.
        "lifts": [round(lifts.at(s)[0], 3) for s in circuit.stations],
        "steepest": max(abs(rise[1]) for rise in rises),
        "steep": [i for i, rise in enumerate(rises) if abs(rise[1]) > STEEPEST],
        "leans": [lean(s) for s in circuit.stations],
        # The same, but above 0 where the left edge is the higher one.
        "tilts": [round(math.degrees(circuit.profile.at(s)[1]), 2) for s in circuit.stations],
        "radii": [corner.radius for corner in circuit.corners],
        "cambers": [corner.features["bank"] for corner in circuit.corners],
        # LEFT or RIGHT.
        "turns": [corner.side for corner in circuit.corners],
        "edges": [[edge(s, side) for s in circuit.stations] for side in SIDES],
        "walls": [[beside(s, side * circuit.wall_at(s, side)) for s in circuit.stations] for side in SIDES],
        "kerbs": [[edge(s, side) for s in (start, *(s for s in circuit.stations if start < s < end), end)] for start, end, side, *_ in circuit.kerbs],
        "start": [edge(0, side) for side in SIDES],
        # What makes the land beside the road: rows of x, y, height and weight, and for each side and station how far the
        # road's shape goes over into the land's.
        "spots": [[round(x + plan.origin[0], 2), round(y + plan.origin[1], 2), round(z, 3), round(weight, 3)]
                  for x, y, z, weight in (*((*sample, 1) for sample in ground.samples), *ground.edges)],
        "runs": [[round(run, 2) for run in ground.runs[side]] for side in SIDES],
        # Where the first car of a race goes first.
        "way": beside(40, 0),
    }


def kinds(_, folders):
    """Which props there are, and what a slider sets of each. And whether the game waits for a track."""
    return {"has_game": folders.has_game, "kinds": {kind: {"name": name, "sliders": sliders} for kind, (name, sliders) in KINDS.items()}}


def props(asked, _):
    """All props, and where they are in the map's coordinates. `idea` asks for others than the usual ones, `add` for one more
    of a kind at a place, and `move` for one of them at another place. That one is the last then, and gives way."""
    drawing = drawing_of(asked)
    land, (left, low) = level_land(drawing["name"], drawing["width"], tuple(map(tuple, drawing["points"])))
    rows = land.proposal(int(asked.get("idea") or 0)) if drawing["props"] is None else drawing["props"]
    if "add" in asked:
        kind, x, y = asked["add"]
        rows.append(land.moved(land.new(kind, 0.0, SIDES[0]), x - left, y - low))
    if "move" in asked:
        i, x, y = asked["move"]
        rows.append(land.moved(rows.pop(range(len(rows))[i]), x - left, y - low))

    def on_map(places):
        return [(round(x + left, 1), round(y + low, 1)) for x, y in places]

    return {
        "props": rows,
        "seen": [{"at": on_map([it["at"]])[0], "parts": [on_map(part) for part in it["parts"]], "line": on_map(it.get("line", ())), "trees": on_map(it.get("trees", ())), "why": it["why"]} for it in land.placed(rows)],
    }


def examine(asked, folders):
    """What is wrong, an estimated lap of the roadster in s, the stations where it takes off, and whether this very track was
    created."""
    circuit, scene, left_out = finished(asked)
    errors = check.layout_errors(circuit)
    lap = track.laps(circuit, {"roadster": Car(read_car(track.car_file("roadster")))})["roadster"]
    flying = [i for i, s in enumerate(circuit.stations) if -circuit.heights.at(s)[2] * lap.speed[i] ** 2 > GRAVITY]
    is_made = not errors and has_files(track_file(folders.made, asked["name"]), circuit, scene)
    return {"errors": errors, "lap": track.minutes(lap.total), "flying": flying, "is_made": is_made, "left_out": left_out}


def save(asked, folders):
    """Keeps the drawing. One with the same name is replaced."""
    drawing = drawing_of(asked)
    path = track_file(folders.made, drawing["name"]).with_suffix(".drawing")
    folders.made.mkdir(parents=True, exist_ok=True)
    kept = {name: value for name, value in drawing.items() if value is not None}
    path.write_text(json.dumps(kept, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    return {"drawing": str(path)}


def drawings(_, folders):
    """All that were kept, by name."""
    found = []
    for path in folders.made.glob("*.drawing"):
        try:
            found.append(drawing_of(json.loads(path.read_text(encoding="utf-8"))))
        except (OSError, KeyError, IndexError, TypeError, ValueError, LayoutError):
            print(f"{path} holds no drawing", file=sys.stderr)
    return {"drawings": sorted(found, key=lambda drawing: drawing["name"].lower())}


def cars():
    return sorted((track.TOP / "content/cars").glob("*.car"))


def line_file(path, car):
    return path.with_suffix(f".{car.stem}.line")


def files_of(path):
    """All that the game needs of a track, or knows what to do with."""
    return [path, path.with_suffix(".scene"), *(line_file(path, car) for car in cars())]


def has_files(path, circuit, scene):
    """Whether they are there, for this circuit and no older one."""
    return has_lines(path, circuit) and path.with_suffix(".scene").read_text(encoding="utf-8") == scene


def has_lines(path, circuit):
    return all(file.exists() for file in files_of(path)) and path.read_text(encoding="utf-8") == track.file_text(circuit)[0]


def made_track(asked, folders):
    path = track_file(folders.made, asked["name"])
    circuit, scene, _ = finished(asked)
    if not has_files(path, circuit, scene):
        raise LayoutError("this track isn't created yet, or has changed since")
    return path


def is_taken(path, player):
    """Whether the game's list has another track in this one's place, such as one from a friend."""
    there = player / "tracks" / path.stem / path.name
    return there.exists() and not (path.exists() and there.read_bytes() == path.read_bytes())


def offer(path, player):
    """Copies a track to where the game finds it for its list, in place of an older version, and says where that is."""
    folder = player / "tracks" / path.stem
    folder.mkdir(parents=True, exist_ok=True)
    for file in files_of(path):
        shutil.copyfile(file, folder / file.name)
    return folder / path.name


def hand_over(path, folders):
    """Offers a track that is ready, and leaves a note of it if the game waits for one. game/content/src/all/drawn.rs reads that."""
    offered = offer(path, folders.player)
    if folders.has_game:
        new = folders.player / "new-track.new"
        new.write_text(path.stem, encoding="utf-8")
        new.replace(folders.player / "new-track.txt")
    return {"track": str(offered)}


def create(asked, folders):
    """Writes the files. An older version of the track is replaced, but one that wasn't created here only if `replace` says so.
    The drivers don't practise again if only the looks changed."""
    if not LAP.exists():
        raise LayoutError(f"{LAP.relative_to(track.TOP)} isn't there: build the game first")
    circuit, scene, _ = finished(asked)
    errors = check.layout_errors(circuit)
    if errors:
        raise LayoutError(errors[0])
    name = asked["name"]
    path = track_file(folders.made, name)
    if (track.TOP / "content/tracks" / path.name).exists():
        raise LayoutError("the game has a track of its own with this name: choose another one")
    if is_taken(path, folders.player) and not asked.get("replace"):
        return {"taken": str(folders.player / "tracks" / path.stem)}
    save(asked, folders)
    is_known = has_lines(path, circuit)
    path.with_suffix(".scene").write_text(scene, encoding="utf-8", newline="\n")
    if is_known:
        return hand_over(path, folders)
    path.write_text(track.file_text(circuit)[0], encoding="utf-8", newline="\n")
    with ThreadPoolExecutor() as pool:
        for car, problem in zip(cars(), pool.map(lambda car: practise(path, car), cars())):
            if problem:
                raise LayoutError(f"the driver of the {car.stem} finds no way round: {problem}")
    return hand_over(path, folders)


def practise(path, car):
    """Writes the line that the computer's drivers follow with this car, and gives what went wrong, if anything did."""
    line = line_file(path, car)
    line.unlink(missing_ok=True)
    ended = subprocess.run([LAP, path, "car", car, "line", line], capture_output=True, text=True, encoding="utf-8")
    if ended.returncode == 0 and line.exists():
        return None
    return (ended.stderr or ended.stdout).strip().split("\n")[-1] or f"it ended with {ended.returncode}"


def race(asked, folders):
    """Opens the game on a track that was created."""
    path = made_track(asked, folders)
    if not GAME.exists():
        raise LayoutError(f"{GAME.name} isn't there")
    # Another track with this name stays where it is.
    subprocess.Popen([GAME, "--track", path if is_taken(path, folders.player) else offer(path, folders.player)])
    return {}


def share(asked, folders):
    """A zip of a track that was created, for friends and for a server."""
    path = made_track(asked, folders)
    packed = io.BytesIO()
    with zipfile.ZipFile(packed, "w", zipfile.ZIP_DEFLATED) as pack:
        # Notepad wants this mark for umlauts, and other programs don't mind it.
        text = "\ufeff" + HOW_TO.format(name=asked["name"], stem=path.stem)
        pack.writestr(f"{path.stem}/READ ME.txt", text.replace("\n", "\r\n").encode())
        for file in files_of(path):
            pack.write(file, f"{path.stem}/{file.name}")
    return {"file": f"{path.stem}.zip", "zip": base64.b64encode(packed.getvalue()).decode()}


ANSWERS = {"/sketch": sketch, "/shape": shape, "/kinds": kinds, "/props": props, "/examine": examine, "/save": save, "/drawings": drawings, "/create": create, "/race": race, "/share": share}


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path not in PAGES or not self._is_from_here():
            return self.send_error(404)
        kind, name = PAGES[self.path]
        self._send(f"{kind}; charset=utf-8", Path(__file__).resolve().with_name(name).read_bytes())

    def do_POST(self):
        size = int(self.headers.get("Content-Length") or 0)
        # Any site can send a form to this computer, but no JSON, unless it is allowed to. Nothing here allows it.
        if self.path not in ANSWERS or not self._is_from_here() or self.headers.get("Content-Type") != "application/json" or size > MOST_ASKED:
            return self.send_error(404)
        try:
            answer = ANSWERS[self.path](json.loads(self.rfile.read(size)), self.server.folders)
        except LayoutError as error:
            answer = {"error": str(error)}
        except OSError as error:
            answer = {"error": f"a file can't be read or written: {error}"}
        except (KeyError, IndexError, TypeError, ValueError):
            return self.send_error(400)
        self._send("application/json", json.dumps(answer).encode())

    def _is_from_here(self):
        """Whether the page was asked for by this address, and not by a name that somebody else has given to it."""
        return self.headers.get("Host") == f"127.0.0.1:{self.server.server_port}"

    def _send(self, kind, body):
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *_):
        pass


class Server(ThreadingHTTPServer):
    # Windows would give a port to two programs then.
    allow_reuse_address = not IS_WINDOWS


def opened(options):
    if options.game and not options.port:
        try:
            return Server(("127.0.0.1", PORT), Handler)
        except OSError:
            pass
    return Server(("127.0.0.1", options.port), Handler)


def input_of_game():
    """The standard input, which the programs that this one starts don't get. On Windows they would hang at their start for as
    long as this one waits for a line."""
    lines = open(os.dup(0), encoding="utf-8")
    with open(os.devnull) as nothing:
        os.dup2(nothing.fileno(), 0)
    return lines


def follow_game(server, lines, show):
    for _ in lines:
        show()
    server.shutdown()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", type=Path, default=track.TOP / "target/tracks", help="the folder for the tracks")
    parser.add_argument("--player", type=Path, default=usual_player(), help="the player's folder, for the game's list of tracks")
    parser.add_argument("--port", type=int, default=0, help="of the page: any free one if left out")
    parser.add_argument("--no-browser", action="store_true", help="only say where the page is")
    parser.add_argument("--game", action="store_true", help="the game has started this, and says so on the standard input")
    options = parser.parse_args()
    with opened(options) as server:
        server.folders = Folders(options.out.resolve(), options.player.resolve(), options.game)
        address = f"http://127.0.0.1:{server.server_port}/"
        show = (lambda: None) if options.no_browser else (lambda: webbrowser.open(address))
        # The game may write a film to the standard output, which is this program's too.
        print(f"the page is at {address}, and {'the end of the game' if options.game else 'Ctrl+C'} ends it", flush=True,
              file=sys.stderr if options.game else sys.stdout)
        if options.game:
            threading.Thread(target=follow_game, args=(server, input_of_game(), show), daemon=True).start()
        show()
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass


if __name__ == "__main__":
    main()
