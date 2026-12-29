# A track of your own

"Draw a track", a small button at the bottom of the menu on the game's start screen, opens a page in the browser, on which one draws a track with the mouse. The game for Windows brings all that this needs, and on Linux the system has to have Python (`python3`). It has been tried on Windows only. On a Mac it doesn't work yet, so the button is missing there.

In a checkout, `tools/track/maker.py` opens the same page without the game. The game has to be built before, on Windows by `tools/windows/build` and on Linux by `tools/rbuild build //game //simlab/lap`.

1. **Draw a loop,** in the direction in which you want to drive. A square of the grid is 100 m wide.
2. **The page makes straights and corners of it.** Pull the corners about, change the radius of each one and the width of the road, and add or remove corners. It says at once what is wrong, and how long a lap of the roadster takes.
3. **"Heights" makes the hills.** It shows the track as a model in space, in which the road and the ground are as high as in the game. Only the road is drawn wider from far away. The lines on the ground are 5 m of height apart, and the road is bluer the higher it is. Press on the road to make a node with a height. Pull its number up or down, or use the slider, to change the height, and pull its dot to move it along the road. Click on it to fly there: one sees the road from the side then, with a car on it that shows how large all is. Drag to turn the model, drag with the right button to move it, and zoom with the wheel. Between two nodes the road stays between their heights. It is red where it is too steep, and orange where the roadster takes off. To move several nodes together, hold Shift and click on them, or draw a box around them: they all go up or down by the same amount. "All at" gives them one height.
4. **"Camber" tilts single corners.** It shows the same model, in which the road itself leans as far as in the game. Click on a corner to fly there: one sees it as from behind the car in the game, whose camera leans by half as much as the road. A dashed line shows the level. Pull a corner's number up or down, or use the slider: up to 15 with its inside down, as in the Karussell of the Nordschleife, or up to 5 the other way. All others follow from their radius, with 3 at most. Where neighbouring corners leave no room to lean over that far, the page says how much fits. The road is blue where it leans into the corner, and orange where it leans out of it. Three buttons say what makes the camber: "Inside lowered" lowers the edge inside the turn and leaves the outer one at the height of the road, "Outside raised" does it the other way round, and "Both" moves each of them by half. To tilt several corners together, hold Shift and click on them or draw a box around them. The slider and the buttons then count for all of them.
5. **"Props" shows what stands beside the track.** The tool puts grandstands where cars brake most, the pits at the start line, and houses, trees, marshal posts and more around the lap. They move along when you change the track, until you change one of them: from then on they are yours, and each stays beside its piece of road. Drag one to move it, click on it to change its size or remove it, and choose another one from the list and click on the map to add it. "New ideas" thinks of others, "Remove all" leaves the bare track, and "All automatic" gives them back to the tool. Zoom with the wheel, and drag the ground to move the map. What has no room is red and says why, and doesn't come into the game. Forests that are less than 80 m apart grow together, unless a building stands between them. Where the ground falls away below a grandstand, a church or a landmark, the game lays earth below it, so that nothing hangs in the air.
6. **Save** keeps the drawing in `target/tracks`, or in `drawings` in the player's folder if the game has opened the page, also if it isn't finished. The list beside it opens it again. That folder has the only copy, so keep `target/tracks` if you clear `target`, or name another one with `--out FOLDER`.
7. **Create** writes the files into the same folder, and the computer's drivers practise with each car, which takes up to half a minute. They needn't do that again if only trees, houses and the like have changed. If the game has opened the page, its start screen changes to the track then, and also to each later version of it. Otherwise it has the track in its list from the next start on.
8. **"Open in game"** starts it right there, if the game didn't open the page, and **"Share"** packs the track into a zip for others.

A track has these files:

| File | What it holds |
|---|---|
| `NAME.track` | The road with its heights, its kerbs, the walls, the grandstands and the start line. The game can't do without this one. |
| `NAME.scene` | The name on the gantry over the start, and all that stands beside the track besides the grandstands |
| `NAME.CAR.line` | The line that opponents follow with this car |
| `NAME.drawing` | The corners, the nodes and the props, for the page only. The game doesn't need it. |

## Where the game finds it

The game offers all tracks in the folder `tracks` among the player's data, after its own ones: `%LOCALAPPDATA%\Trailbrake\tracks` on Windows, `~/.local/share/trailbrake/tracks` on Linux and `~/Library/Application Support/Trailbrake/tracks` on a Mac. Folders in it are fine. "Create" copies the track there, in place of its older version. If there is another track with this name, such as one from a friend, the page asks first. On Linux it takes the folder of `tools/play`, `trailbrake-test-data`, and `--player FOLDER` names another one. To take a track out of the list, delete its folder there.

## With others

"Share" makes `NAME.zip`, with a text that says what to do. Everybody unpacks it into that folder and needs the same version of the game. Whoever hosts also copies the files into the server's `content/tracks` and writes `track = NAME.track` in `server.txt`. When somebody joins, the game changes to the track by itself. Who doesn't have it is told its name.

A changed track is another one, also with the same name: it has its own best laps, and everybody needs the new zip.

## What it can't do yet

- There is only grass between the road and the walls. Gravel needs a layout by hand, as those in `tools/track/layouts/`.
- The asphalt has the same mild bumps all around, as on a road that is quite new. The game's own tracks are smoother in some places and rougher in others.
- The page shows houses about where they are. The game chooses how wide each house in a row is, and leaves out those without room.
- The page opens drawings, but no `.track` file.
- A bridge isn't possible: the road can't cross itself, however high it is there.
- The walls aren't safe by the rules for the game's own tracks. `tools/track/check.py` limits how fast a car hits one of those, and a drawn track may have faster places.
- The game doesn't fetch a track from a server.

## How it works

- **`tools/track/sketch.py`** finds the corners. The line between two bends is straightest in its middle, so that decides where a straight lies, and neighbouring straights meet in the corners' points. A corner without room is left out. The two legs of a hairpin that is too tight move apart.
- **`tools/track/plan.py`** makes a layout of the points, with all that the layouts by hand have: easing curves, banking, kerbs, walls, sectors and the start line, which goes onto the longest straight. So the rest of the tool takes it as one of them. A radius that has no room gets smaller. A node keeps its corner and its share of the way to the next one, so it stays in place while others are moved. At most 17% of slope are allowed, and crests and dips need a radius of 40 m. The road leans over to a camber so slowly that no car takes off, which begins well before a tight corner and ends well after it. A camber without the room for that gets smaller, and the page says so. From 7 degrees on, `sim/track` also raises the land behind a corner's outer edge and lowers it behind the inner one, so that a car that goes straight on finds no ramp. If only one edge makes the camber, the middle of the road goes up or down by half of that, in addition to the hills.
- **`tools/track/props.py`** knows where props have room, thinks of some that suit the track, and makes rows of the files from them. A prop keeps its corner, its share of the way to the next one, and how far behind the wall it is. Grandstands and pits go into the `.track` file, since they are part of what the drivers read, and all else into the `.scene` file.
- **`tools/track/maker.py`** serves the page, `maker.html`, to this computer only, and refuses what other sites ask for. The game starts it with `--game` as a program of its own, which ends with the game. For a track that is ready it leaves a note in the player's folder, `new-track.txt`, and the start screen looks for that.
- **`tools/track/pack`** puts all of this into the game's package, with the tool that makes the lines and Python for Windows, which `tools/windows/python` gets.
- **`tools/track/model.js`** draws the model for the heights and the camber. It makes the land in the same way as `ground.py`, so a change there belongs here too.

`tools/track/test_track.py` tests all of the Python files. Before the first version, 96 drives on 32 random tracks were tried, with each of the three cars, and all of them found a line. So they did on 47 more with random hills, up to 17% steep, and on 59 with random cambers from -5 to 15 degrees besides. Since the road leans over slowly, 40 more with random cambers were tried.
