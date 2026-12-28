# Exercises from an AI agent

Status: a plan of 2026-12-28, not begun. It is the closer plan for the second part of [PRACTICE.md](PRACTICE.md), whose decisions in section 7 hold here too. Section 7 below has what the owner still has to decide. Nothing marked "to measure" has been measured.

## Overview

The player tells an agent of their own, such as Claude, "I keep losing time in Köhlerkehre". It looks at their laps, sets up an exercise there, and the game begins it. Afterwards the agent reads how the attempts went and makes the next one.

1. **A small program beside the game** is the MCP server. The agent's app starts it. It reads kept laps, writes exercises and reads results.
2. **The two meet only in the player's folder.** The game opens no port, and works the same if that program isn't there.
3. **Every start is driven, never made up.** Either it is a piece of a drive that was recorded, or the computer's driver drives there first. Both end in the `Lesson` that step 4 has built, so the attempts, the ghost and the list stay as they are.
4. **The computer's driver comes first,** since the player gets something from it without any agent: buttons for "faster" and "slower".
5. **Opponents come last,** after the new drivers.

## 1. An exercise

A text in the format of the other data files, of 16 KB at most:

```text
[exercise]
version = 1
track = falkenbruch
car = roadster
title = Köhlerkehre, 5 km/h faster
# What the player reads before the first attempt.
note = Brake at the same place as before and turn in later.

[start]
place = 2010        # m along the track from the start line
offset = 3.5        # m to the left of the middle
speed = 51.4        # m/s
gear = 4

[end]
place = 2260

[goal]
time = 9.8          # s
times = 3           # so many attempts in a row
then = faster       # or next, or stay
by = 1.4            # m/s
```

- **`[start]` is a wish,** as above, or **a piece of a kept lap**: the lap's name with two times. The second is exact, but needs the lap's recording, of which the game keeps the last 100. If that is gone, the exercise is refused with that reason, and the agent can make a wish from what the lap shows at that place.
- **The file never holds a car's state.** That would be exact only with the same physics, and a made-up one could be a car that can't exist. This leaves out the "moment" of the first outline.
- **Also possible:** a setup by its name or with values within the car's limits, new or warm tyres, the aids, and the automatic. What is left out is as the player has it.
- **The player's own car, setup and aids are back** once the exercise is over, as in step 4.
- **Several exercises can wait in a row** as one set, for "next". It is one file with up to 20, so that a set is there as a whole or not at all.

## 2. A wish

1. The computer's driver starts from the grid without a picture, on its practised line for that car and track, or on a calculated one.
2. From some way before the start on, its line bends over to the wished offset, and its speed goes to the wished one.
3. From there it drives to the end point as fast as it can.
4. All its inputs are kept as those of a recording are, and `Lesson` presses the button of the exercise at the two places.

- **The computer's drive through the piece is the first ghost,** and its time the first to beat. So the player always sees one way to do it.
- **What it can't do is refused with the best that it can:** "The car gets there at 187 km/h at most." The limits for "got there" are 0.5 m, 0.5 m/s and the right gear. They are a first guess, **to measure**.
- **It takes about a second,** if a lap takes 100,000 ticks of 5 to 10 microseconds. **To measure,** with the time for its line. It runs on a thread of its own, during the attempts before.
- **"Faster" and "slower"** are the same place with 5 km/h more or less. This also works in an exercise that the player made with the button: place, offset, gear and speed are those of its start.

**The risk is here.** Nobody has tried whether the driver gets to any place, offset and speed well enough, above all in the middle of a corner. So step 5 begins with a measurement: a wish every 50 m, on three tracks with three cars, at the driver's own speed and up to 10 km/h above and below, and at three offsets. If fewer than nine of ten that the car could do succeed, the owner hears of it before anything else is built.

## 3. The folder

| File | Written by | Holds |
|---|---|---|
| `practice/NUMBER.exercise` | The agent's program | One exercise or a set |
| `practice/NUMBER.result` | The game | Each attempt: time, whether it was done, why not, the key speeds, and the reason if the exercise was refused |
| `practice/game.txt` | The game | Whether it runs, its version, track, car, and the number of the present exercise |

- **Both programs use `game/store`:** a file is written under another name and then renamed, names have only letters, digits and hyphens, and each kind has a largest size.
- **A number is given once.** It is one more than the highest there, and the program refuses to write over a file. The last 100 are kept.
- **The game looks once a second,** and only at the list of names. If several wait, the newest counts, and the others get the result "replaced".
- **A refused one never takes the place of the one that runs.**
- **When it begins:** during an exercise, after the present attempt, with its title and note on the display. That is decided. At any other time, see section 7.

## 4. The agent's program

`TrailbrakeAgent` is in the download beside the game, for Linux and Windows, written in Rattle as the rest is. It speaks MCP over its standard input and output, by hand, since there is no library for it in Rattle.

- **Protocol:** the current revision is 2026-07-28 and has no handshake: `server/discover`, `tools/list` and `tools/call`. Agents that are older than that begin with `initialize`, so it answers this and `ping` too. Which of the two the common apps use today is looked up at the start of step 7.
- **JSON** gets a small package of its own, `text/json`: up to 1 MB for a message and 32 levels, tested with damaged texts.

| Tool | Answers with |
|---|---|
| `overview` | Whether the game runs, and with what; tracks, cars, setups, and what an exercise may hold |
| `track` | Corners with names, where they begin and end, radius, width |
| `laps` | Kept laps of a track and car, with sector times |
| `look_at_lap` | One piece of a lap: a line every few metres with speed, pedals, steering, gear and offset, and for each corner where braking began, the least speed and where the throttle came. With a second lap, the difference. |
| `try_exercise` | The computer's driver drives it. Whether it can be done, and in what time. |
| `set_exercise` | Its number, or a clear reason why not |
| `results` | All attempts of an exercise |

- **Times, speeds and places are given in words that a person uses too,** such as km/h and the corner's name, so that the agent has less to work out wrongly.
- **Corners are only a comment in the track files today.** `tools/track/track.py` gets to write them into a file of their own, as it does for the cameras. A new section in the track file would change its number, and with that the comparison with old laps and recordings.

**What it can't do:**

- No tool changes settings, deletes or changes laps, drives the car, starts programs or takes a path. The only files that it writes are its exercises.
- It may use neither `net` nor sockets nor processes. `tools/check_packages.py` gets a rule for that, so it is refused at the build.
- What it hands to the agent is numbers, the game's own words, and names. Names in the player's folder may come from strangers, so only letters, digits, spaces and hyphens of them get through, 40 at most. Otherwise one could hide an order to the agent in a name.
- **What the agent itself does with the data is up to the player's agent.** It sends what it reads to its maker. The page about it says so in plain words.

## 5. Goals

- **Reached** means so many attempts done in a row, each under the time if there is one.
- **Then:** `stay` goes on, `faster` makes the next wish with `by` more speed, and `next` takes the next of the set. The computer's driver works that out while the player still drives, so there is no wait. If it can't be done any more, the exercise stays as it is and says so.
- **Buttons in the pause and on the gamepad's exercise menu:** "Faster", "Slower", "Next". They count after the present attempt.

## 6. Steps

| Step | What | Shown by |
|---|---|---|
| 5. Drive to a wish | The measurement of section 2, then `Lesson` from a wish, and "Faster" and "Slower" in an exercise. **Test version, no agent needed.** | The measurement again in `simlab`, and one wish in the part `laps` of `game/check.sh` |
| 6. Files | Reading and writing exercises, results and `game.txt`; the game takes up new ones | Damaged and too large files in unit tests; one script that puts a file into the folder while the game drives |
| 7. The agent's program | `text/json`, the corners, the seven tools, the download, a page on how to add it to an agent. **Test version with the owner's own agent.** | A script that talks to it as an old and as a new client, with broken messages too |
| 8. Goals and sets | Section 5. **Test version.** | Unit tests of the rules |
| 9. Opponents | Place, speed and strength of other cars. It gets a plan of its own, since today an exercise is for a drive alone and a race is another kind of session. After the new drivers of the racecraft thread. | |

- Steps 5 to 8 are each reviewed and merged by themselves. Only step 7 needs a change to the downloads.
- Step 6 is of no use to players without step 7, so no release announces it.
- **Checks:** the wish and the file go into runs of `laps` that are there already, and the talk with the agent's program needs no game. The aim is 10 s in total.

## 7. For the owner to decide

| | Proposed | Why |
|---|---|---|
| 1. A new exercise while no exercise runs | A notice and a button to begin. By itself only during an exercise. | Otherwise an agent could end a good lap. Never in a race or online. |
| 2. A switch in the settings, "Exercises from an agent" | Yes, off at first | Whoever doesn't use it has nothing that looks for files. The agent is told that it is off, and can say so. |
| 3. Order | "Faster" and "Slower" first, then the agent | It tries out the risky part, and is of use to everybody |
| 4. Opponents | After the new drivers, with a plan of their own | Their drivers are being changed right now |

**Not tested by anybody so far:** a real steering wheel, as in the first part.
