# A GT3 car

Status: the owner made the decisions in section 8 on 2026-12-26. Steps 1 to 5 are built, and one limit of the races is open, in section 8.

## Overview

A second car: a closed racing coupé with a wing, slicks and about 540 hp, as in the GT3 class. One chooses it on the start screen, and drives it alone, against the computer and on a server.

1. **The physics can do it already.** Every value of a car is in its file, downforce included. A rough GT3 car, written for this plan, laps the Falkenbruchring cleanly in 1:33.2. The roadster takes 1:55.7.
2. **What stands in the way are numbers of the roadster in the code:** in the tyres, ABS, the opponents and the steering by keyboard. They have to come from the car.
3. **The roadster may change a little.** The players' best times then begin again, which the owner accepts for now. So a fix may simply apply to both cars. All such changes go into step 1, so that this happens once.
4. **Feel comes before looks.** The owner drives the car with a made-up body first. The model, which is the largest piece, is made once the car's size is settled.

## 1. Where things stand

Read in the code at 559bdd0. Measured on the owner's Mac with stock Rust, in copies outside the repository.

### What works for a second car without a change

| | |
|---|---|
| Car file | All of chassis, tyres, engine, gearbox, ABS and traction control. All limits of the reader admit a GT3 car. |
| Contact and tow | Go by each car's own body |
| Sound | Takes cylinders (up to 12), engine speeds and torque from the car |
| Laps and setups | Have a folder for each car |
| Changing car while the game runs | F5 does it, with the model and the sound |
| A car without a model | Gets a made-up body, which is open and has no wing |

### What is tied to the roadster

| Where | What | What it does to a GT3 car |
|---|---|---|
| `sim/tyre/src/all/rubber.rs` | Tyres must have their full grip at 45 °C outside and 55 °C inside | **A car with slicks that are best from 75 to 95 °C isn't loaded at all** |
| `sim/aids/src/all/reference.rs` | `MOST_PUSH`: the control unit believes in 15 m/s² at most | **ABS loses the car's speed.** From 200 km/h it stops in 140 m, and locked wheels in 116 m |
| `sim/racecraft/src/all.rs`, `sim/driver/src/all/practised.rs` | A car is 3.96 m long and 1.74 m wide, and follows with brakes of 5 m/s² | Opponents hit the test's stranger from behind once a race. With the right size they never did. |
| `game/input/src/all/filter.rs` | `GRIP` 9.4 m/s² | Keys, stick and mouse are held back too early, above all at speed. Read in the code, not tried. |
| `game/src/racing.rs`, `net`, `server/src/files.rs`, `tools/server/pack` | The opponents' car and the server's is `roadster.car`, and a track has one practised line | No race, no server |
| `game/src/screens`, `game/src/game.rs` | No choice of a car. The folder of setups stays that of the first car. | Only `--car FILE` |
| `game/hud/src/all/radar.rs`, `game/src/nearby.rs` | Cars on the radar have the roadster's size | Too small by a sixth |
| `simlab`, `ci.sh`, `tools/check_setups`, `tools/looks`, `assets/cars/modelling` | One car's file, and expected values for road tyres without downforce | Not tested |

### The rough car, measured

| | Roadster | Rough GT3 car |
|---|---|---|
| Mass with driver, power | 1000 kg, 149 kW (200 hp) | 1370 kg, 405 kW (543 hp) |
| 0 to 100 km/h, top speed | 5.6 s, 246 km/h | 3.7 s, 280 km/h |
| 200 km/h to rest with ABS | 129 m | 88 m, with the limit of 15 m/s² raised |
| Steady turn on a plane | 0.96 g | 1.28 g |
| Most in a bend of the Falkenbruchring | 1.25 g | 2.05 g |
| Lap by the computer's driver | 115.67 s | 93.21 s, never off the track |
| `simlab`, checks not met | 0 of 317 | 26, in 4 of the 16 tests that were run. With that limit raised and a slick's temperatures, those 4 had 17. |

What the trials showed:

- **The computer's driver needs no change.** Its cap of 2 g and its 6 rounds for the speed in a bend looked too small for downforce. With 5 g and 60 rounds the lap is no quicker, and working out the plans for a race takes far longer.
- **Raising `MOST_PUSH` to 40 m/s² repairs the lost speed,** and the roadster still meets all 317 checks of `simlab`. But its reference drives end differently, so `physics check` and `races rules check` ask for new numbers. The players' best times then begin again, and older recordings can't be played.
- **Twelve rough GT3 cars can race.** With their own size and line, the opponents hit nobody in 4 races of 3 laps, and none left the road. Only the test's stranger, who doesn't look to the side, drove into others, 3 times. `races rude` and 6 races of `races chase` went well. One limit of nine is broken: they change their mind 5.6 times a minute, and 4 are allowed.
- **A tick** with twelve takes 67 µs instead of 54 µs, so a server can bear it.
- **The rest of what isn't met** has two kinds. Some expected values are for a car without downforce on road tyres. Others may be real: the brake force swings under ABS, a wheel takes long to roll again, and humps cost the brakes more. Step 2 has to tell them apart.

## 2. The car

**Our own invention,** as the roadster: a front-engined coupé with a V8, wide arches, a splitter and a wing on the boot. No badge, and nothing that recalls a real make. The file is `gt3.car`, and players see "GT3".

| | Starting value | From |
|---|---|---|
| Mass | 1370 kg with driver and fuel, 48% on the front axle | About 1,250 kg for the [Porsche 911 GT3 R](https://racing.porsche.com/en-GB/cars/911-gt3-r-992), and an estimated 120 kg for driver and fuel |
| Size | 4.70 m long, 2.03 m wide, wheelbase 2.70 m | Between that car (2.51 m) and the [BMW M4 GT3 EVO](https://www.bmw-m.com/en_PM/fastlane/motorsport/race-cars/bmw-m4-gt3-evo.html) (5.02 by 2.04 m, 2.92 m) |
| Engine | V8, 405 kW at 7000 rpm, 600 N m, limit 7800 rpm | 404 kW and 650 N m from 6.3 l for the [Mercedes-AMG GT3](https://mercedes-amg.com/en/mercedes-amg-gt3), 416 kW for the Porsche |
| Gearbox | 6 gears, sequential, a shift takes 60 ms | Both have 6 gears in sequence. The time is an estimate. |
| Tyres | Slicks, best from 75 to 95 °C, start at 75 °C | No maker's number found. Other simulations are said to use [65 to 80 °C](https://support.gosetups.gg/hc/en-gb/articles/23222442800018-What-Are-the-Optimal-Tyre-Temperatures-in-ACC) or [70 to 95 °C](https://boxthislap.org/project-motor-racing-gt3-tyre-temperatures-guide-update-1-6-0-1/). |
| Grip | About 1.5 times the load on the wheel | Estimate |
| Downforce | 9.2 kN at 250 km/h, 44% in front; drag 0.70 N/(m/s)² | Estimate |
| Springs and bars, front and rear | 115 and 130 kN/m, 45 and 15 kN/m | Estimate |
| Brakes | 14 kN m, 70% of it in front | Estimate |
| Slip that ABS allows, and traction control | 8%, and 4.5% in a turn; 10%, and 7% in a turn | Estimate |

**The estimates are the weak point,** which the owner accepts. I found no published figures for downforce, drag, tyre grip or wheel rates of a GT3 car. The rules of the class balance the cars and change with each season, so there is no single right value either. We tune by what is known, which is power, mass and 0 to 100 km/h in [3.0 s](https://mercedes-amg.com/en/mercedes-amg-gt3), where the rough car takes 3.7 s, and by how it feels to the owner. The car file says of each value whether it is a source, a calculation or an estimate.

## 3. In and out

**In:** the car with its physics, ABS and traction control; choosing it; time trial, laps and ghost; the eight values of a setup, with a steady and a lively one; races against up to 11 opponents in the same car; a server with this car for everybody; a model with a cabin; its sound.

**Out, for now:**

- races with both cars, and classes
- the wing as a setup value, which comes after the first release
- downforce that depends on ride height, or that is lost behind another car. So following is easier than in a real GT3 car, since the tow only lowers drag.
- pit stops, fuel, damage, other tyres, rain
- liveries, a digital dashboard that works, headlamps that light the road

## 4. Design

### Numbers that come from the car

| Number | Now | Then |
|---|---|---|
| Temperature at which tyres have their full grip | 45 and 55 °C | The car's `start_surface` and `start_core`. `garage` overwrites them for its cold start, so it must keep the reference apart. |
| What the control unit believes in | 15 m/s² | 40 m/s² for all cars, as tried in section 1. No car brakes harder. |
| Length, width, following distance, distance from the edge | Constants | From the car's `BodyParams` and its `Limits`. The roadster's may come out slightly different from today's. |
| Grip for steering by keys, stick and mouse | 9.4 m/s² | `CarInfo` gets the grip in a turn at rest and how it grows with the square of the speed. Also length and width, for the radar. |

**The new numbers of the roadster** are written once, at the end of step 1: `physics driving`, `races rules write`, and its practised line. The commit and `NEWS.md` say that best times begin again.

**Found on the way, and not in the table above:** ABS and traction control took a turn at 9.5 m/s² for the hardest, in `sim/aids`. Now it is what the car holds, as for the steering. The labs in `simlab` and the radar's warnings also knew the roadster's size, and the opponents' brakes. A key without ABS pressed the brakes to 66%, just short of where the roadster's wheels lock, and the GT3 car's lock at half the pedal. So `CarInfo` also has the pedal that locks them.

**Where the two cars' checks differ,** `garage::expected` has both limits, with the reason beside it. `tools/check_car` runs all of them for one car, and `tools/check_setups` has a few for each car by its name.

**Kept laps hold a `CarInfo` too** (`game/laps/src/all/head.rs`). The players' old laps stay in the list, although they no longer count as best times. For that, a number that is missing in the file gets the roadster's value, which is one line for each.

### Choosing the car

- **"Car: Roadster / GT3"** at the top of the start screen. It changes the car behind the menu by the way that F5 has: read, upload, swap. The choice is kept as `car = gt3` in the settings.
- **Everything goes by it:** laps, ghost, setups, race and the title. `Setups` must change its folder with the car, which it doesn't do today.
- **A list in the code** has file, name and one sentence for each car. A name in `roadster.car` would change the number of the file, and with it the best times.
- **`--car FILE`** still beats it, for one run.

**As built in step 3:** the list is `game/settings/src/all/cars.rs`, and `game/src/cars.rs` numbers these cars and those of `--car` and `--compare`. Whoever chooses "Drive" or another page while the car is on its way gets there once it has come, with its last setup, so no drive begins in the wrong car. If a car can't be read, the setting goes back.

**The body that is made up** has a roof, windows and a wing if the car has slicks, by how hard it holds in a slow turn (`game/view/src/all/coupe.rs`), and is as long and wide as `CarInfo` says.

**Power steering,** which wasn't planned: the force in this car's rack is 2.45 times the roadster's, and with it a rim with a motor swung by itself in 10 of 24 checks of `wheel_lab`. So `gt3.car` has `[power_steering]`, which leaves 40% for the hands, and now none does. It moves no car, so best laps don't depend on it.

### Races

- **The opponents drive the player's car.** Their line is practised for one track and one car, so the files become `falkenbruch.roadster.line` and `falkenbruch.gt3.line`. Recordings know a line by its content and not its name, so the new names cost nothing.
- **`Ring`** is kept for each car. The opponents' look and sound change with it, which today stay those of the first race.
- **Changes of mind:** the limit of 4 a minute has to hold with the GT3 car too. The limit stays, and the numbers in `racecraft` that depend on speed or brakes are looked at.

### Server

- **`car = gt3` in `server.txt`,** and the roadster without it. One car for everybody, computer's drivers included.
- **The refusal names the server's car,** and the game then changes to it and asks again. So nobody has to know it before. This changes the packet, which costs nothing, since all need the same version anyway.
- `tools/server/pack` takes both cars and their lines.

**As built in step 4:**

- **The opponents drive the player's car if the track has a line that was practised with it,** and else the roadster, so a car from `--car` and one that nobody has practised with yet can race too. If the track has no line for the roadster either, "Race" says why there is none. "Multiplayer" is always open, since the game changes to the server's car anyway.
- **What depends on the car in `racecraft`:** a car that brakes twice as hard gains and loses twice as many metres by each way through the next seconds. So changing one's mind costs more metres (`Form::vigour`: how much harder than the roadster it brakes at 60 m/s, 1.78 for the GT3), and a driver looks as many times further ahead. A move to the side goes with as many times the push, since a GT3 car has left the braking zone before a slow move is over: without that, the hardest contact was at 6.0 m/s, and 5 are allowed. At the start, the throttle stays down until past the car's own first shift. For the roadster all of them are what they were, to the last bit. `races rules` now has a race with a quicker car as well, since it noticed none of them before.
- **The names of the server's car and track are in its answer to the first packet,** together with the checksum. The game only goes by the car's so far. A game with another car becomes a drive alone for a moment, reads the car, and asks once more. It does so once for each attempt to join, so a server that names another car each time can't keep it busy.

### Model and sound

- **By a script in Blender,** as for the roadster. Fittings, wheels, seats, driver and shade can be used again. New are the skin, roof with glass all round, wing, splitter, roll cage, racing seat and the steering wheel.
- **The checks in `fit.py` and `convert.py`** take the car as an argument instead of `roadster.car`. The limits stay: 92,000 triangles, wheels to 5 mm, a free view from the driver's eye.
- **The cockpit camera** gets a roof and pillars around it, so shadows and glass there need a look of their own.
- **Until then** the made-up body gets a wing and a roof line, so that opponents look like something.
- **Sound:** a V8 with a louder exhaust and gears that whine. The engine model fires evenly, so the burble of a big American V8 is out.

**As built in step 5:**

- **`assets/cars/gt3.py`** builds the car from numbers, as `roadster.py` does, and both share `modelling/file.py`. Pedals, driver and the ways to draw, cut and roll the skin are the roadster's. It takes about a minute, and [assets/cars/README.md](../assets/cars/README.md) lists what is on the car.
- **What a closed car has to let its driver see:** the roadster's limits compare with an open cockpit, so this car has its own. A pillar may hide 6° of the horizon on each side, and pillar and mirror together 14° of the road. Nothing nearer than about 13 m is judged, which is 4.5° below the horizon. Within 10° of straight ahead, the roof begins at least 8° above it.
- **`tools/model/convert.py`** makes the models of all cars that have a `.glb`, and takes a car's name for one of them.
- **The sound of a racing car** goes to every car that holds more than 12 m/s² in a slow turn, since such a car stands on slicks: a catalyst and a silencer that let the rasp out, stronger bangs on lifting, and gears with straight teeth. The roadster's sound is the same to the last bit.
- **`tools/looks`** draws every car that has a model. Those of the GT3 are eight views of the car, with `gt3_` before their names.

## 5. Steps

One branch for each step, merged only after the owner agrees. Every step ends with `tools/macos/check`.

| Step | Work | Done when |
|---|---|---|
| 1. Free the code of the roadster | The four numbers of section 4 in `sim/tyre`, `sim/aids`, `sim/driver`, `sim/racecraft`, `game/input`; `CarInfo` in `types`; radar | `simlab all`, `check_races` and `check_setups` pass for the roadster, and its lap is within 0.5 s of today's 115.67 s. The new numbers and its line are committed, once. Laps from before are still in the list. A car with slicks loads. |
| 2. The car | `gt3.car` with a reason for each value; `simlab` works out its expectations with downforce and slicks; a steady and a lively setup | `simlab all` passes for both cars. Each check whose limit differs between them says why. `check_setups` passes for both. |
| 3. Choosing, and **first test version** | Start screen, setting, setups, laps; the made-up body with a wing | The owner has driven it, and says what to change. Repeat steps 2 and 3 until it feels right. **Then the size is fixed.** |
| 4. Races and server | Line, `Ring`, opponents' look; the server's `car` | `check_races` keeps all nine limits with both cars. `online.py` joins a server with the other car. **Second test version.** |
| 5. Model and sound, alongside step 4 | `assets/cars/gt3.py`, `gt3.model`, the voice | First a grey shape for the owner to accept, then the whole. `tools/looks` has pictures of both cars, and the roadster's don't change. **Third test version.** |
| 6. Finish | `CONVENTIONS.md`, `M4-OPPONENTS.md`, `assets/cars/README.md`, `NEWS.md`, the page on itch.io | Merged. The release and the owner's server need their own go-ahead. |

Steps 1 and 2 come first, one after the other. After step 3, steps 4 and 5 touch different folders and can run at the same time.

**To try in the first test version:** braking from full speed at the end of the straight, with and without ABS. The slow bend at 2150 m, where there is hardly any downforce, against the fast ones at 200 and 1500 m. A lap by keyboard. Does it slide in a way that one can catch? Are the first bends on fresh tyres too easy or too hard?

## 6. Tests

- **Each number of section 4** gets a test with a car that isn't the roadster, since a constant that was forgotten doesn't show with the roadster.
- **ABS** from 200 and 250 km/h: the control unit's speed is off by 1 m/s at most, and it stops shorter than with locked wheels.
- **Downforce:** the grip in a turn at 100, 150, 200 and 250 km/h, against a calculation by hand.
- **A lap in the files of an older version** is read, shown and driven against.
- **Changing cars** on the start screen, back and forth, and in the middle of loading: the laps, setups and ghost are always those of the car.
- **Planted bugs,** as in the milestones before: swap the two cars' lines, sizes and folders, and see whether a test notices.

## 7. What to know before

- **Owed on the Linux PC,** as for M3 to M5: `ci.sh` and the proofs, here for `tyre`, `aids`, `sim`, `driver`, `racecraft`, `types`, `input`, `laps`, `wire`, `host`, `guest` and what depends on them. Step 1 changes code with contracts, so this debt grows.
- **Blender 5.3.0 is on the Mac** since 2026-12-26, at `/Applications/Blender.app/Contents/MacOS/Blender`. That is the version that made the roadster on the Linux PC, so don't update it, and Homebrew has a newer one. Run there, `roadster.py` gives the same shape, to 2·10⁻¹⁹ m, and the converter accepts it. But a few bytes of both files differ, so leave the committed `roadster.glb` and `roadster.model` alone, and make the GT3 car's always on one of the two computers. It took 3 min 44 s.
- **The branch `t3/increase-track-visual-fidelity`** is being worked on. It may change the pictures of `tools/looks` as well, so whoever merges second has to look at them again.
- **No test version can join the owner's server,** since the versions differ. `online.py` tries it on the Mac.
- **The slicks' heat isn't tried out.** Laps were measured with tyres held at one temperature. In the first trials, a tyre that got too hot still had 9% less grip 10 s later, where the test allows 1%.

## 8. Decisions

Made by the owner on 2026-12-26:

1. **The car:** a front-engined V8 coupé, our own invention.
2. **The first release has all of it:** driving alone, races and the server.
3. **The wing can be set later,** after the first release.
4. **The model is made on the Mac.** Blender is installed.
5. **The roadster's best times may begin again,** so its physics needn't stay the same for now.
6. **Estimated values are fine** where nothing is published. The test drives decide.

Made after the first test drive, on 2026-12-26, when the owner accepted steps 1 to 3:

7. **A looser limit for the roadster's random setups:** braking by key without ABS may take 47 m there. One of them needs 45.6 m, which is 16% more than a good trigger. A stronger key brake would lock a wheel of the GT3 on gravel.
8. **`check_races` depends on its seed:** the full run breaks one limit with seed 101, as it did before this car with 201 and 501. Step 4 lets it judge several seeds together.

### Decided overnight, for the owner to confirm

On 2026-12-27, while the owner slept, by their wish to go on with what is recommended:

1. **Several seeds together (decision 8):** `check_races` drives 50 races from each of the seeds 101, 201 and 501, 150 in all, with each car. Rates and what may never happen are judged over all 150. The hardest contact and the longest time off the road are the greatest of all races, which grow with their number, so of these the middle one of the three groups counts, and no group may be over twice the limit. So the numbers stay, but one group of three may now go beyond two of them.
2. **After a visit to a server with another car, that car stays chosen,** as if the player had chosen it on the start screen. Its setup is the one that they had last for it.
3. **A car without a practised line races against roadsters,** as a car from `--car` did before, instead of not at all.
4. **The model is made on this PC,** not on the Mac as decision 4 said, with Blender 5.3.0 as well. The owner agreed to that before the night. Always make it here, since the bytes differ between computers.
5. **A racing car is told by its grip,** and not by a new line in its file, which every best lap and server would have to know.

**The owner agreed to point 1 on 2026-12-27:** the middle one of the three groups counts, although that lets one of them go beyond a limit. The numbers of all groups before the repairs below, for the seeds 101, 201 and 501:

| Car | Hardest contact, 5 m/s allowed | Longest time off the road, 1 s allowed |
|---|---|---|
| Roadster | 4.55, 4.48 and 3.08 m/s | **1.73**, 0.00 and **1.70 s** |
| GT3 | 3.22, **5.99** and 4.54 m/s | 0.40, 0.00 and 0.00 s |

So one limit is kept only because the middle one counts: the GT3's hardest contact, 5.99 m/s with seed 201. If every group had to keep the limits, `check_races` would fail for both cars.

### Open: limits that the races break

**Both cars keep every limit on the Falkenbruchring now.** They didn't, and there were two faults behind it, one in the ABS and one in the drivers. Both are mended, and the limits and the seeds stayed as they are. With the GT3 and seed 501, one contact is above the limit, at 5.74 m/s. By point 1 above that may stand.

**The ABS, mended on 2026-12-27** by the owner's decision, in `sim/aids/src/all/reference.rs`:

1. **What was wrong:** in 1.8 s of hard braking, the control unit's idea of the car's speed got up to 1.2 m/s too low. If the driver then let go for a moment, it took the gap for a slope of up to 14°, believed the car to be up to 3.9 m/s quicker than it was, and opened the brakes. With the pedal all the way down, the car's braking fell from 11 to 1.4 m/s².
2. **A slope is only learnt once the foot has been off the brake for 0.2 s.** That time has a clock of its own, `released`. How long ABS has kept a wheel's brake open says nothing of the foot: after a hump, that would have let the fault back in.
3. **Each car dives by its own springs.** The control unit took 2% of what its accelerometer shows for the nose going down, with every car. `dive` in `sim/sim/src/all/compose.rs` works it out from the springs, tyres, links and the brake balance: 2.7% for the roadster, and 0.7% for the GT3.
4. **The light wheel in a bend doesn't tell the speed.** ABS keeps the inner front wheel's brake next to open there, and the control unit took it for one that rolls freely. It slips by 13% all the same, and that was learnt as a slope.
5. **The GT3's ABS allows 7% of slip instead of 8%.** It knows the speed better now, so it really reached the 8%, and that left too little grip for steering: without practice, a driver ran wide with 96 of 189 setups at 7.5%. With 7% it is 17, and it was 19 before.

| Stop down to 10 km/h | Before | Now | Without a lift |
|---|---|---|---|
| Roadster, from 147 km/h, after 1.8 s on the full pedal and 0.1 s off it | 86.6 m | 72.3 m | 72.2 m |
| Roadster, from 74 km/h, the same | 24.1 m | 18.7 m | 18.6 m |

From 250 km/h without a lift, the GT3 stops in 119.4 m, where it needed 121.9 m, and the roadster in 194.7 m as before. A lap with ABS and traction control takes as long as before, to 0.01 s.

- **What it costs:** a real slope is learnt later. If the road goes from 10% down to 10% up while the driver is on and off the brake twice a second, the GT3 needs 85.9 m from 200 km/h instead of 81.6 m.
- **What it doesn't cure:** a pedal that is just too light for ABS lets the wheels slip by some 5%, and the control unit takes them for rolling ones. After 1.8 s it is up to 2 m/s too low, with more brake in front than usual. A full stop after that takes up to 2 m longer.
- **The tests:** `a_short_lift_is_no_slope` and `it_knows_how_far_the_car_dives` in `sim/aids`, `a_car_dives_as_its_control_unit_believes` in `sim/sim`, and "letting go for a moment" in `simlab abs`.

**The races between the two repairs,** 50 for each seed, with the drivers of step 4. Nobody has driven 701 and 801 without a mend of the ABS:

| Seed | 101 | 201 | 501 | 701 | 801 |
|---|---|---|---|---|---|
| Roadster before, hardest contact in m/s, 5 allowed | 4.55 | 4.48 | 3.08 | | |
| Roadster now | 4.19 | 3.80 | **14.45** | 3.52 | **5.07** |
| Roadster before, longest time off the road in s, 1 allowed | **1.73** | 0.00 | **1.70** | | |
| Roadster now | 0.00 | 0.00 | 0.00 | **1.29** | 0.00 |
| GT3 before, hardest contact | 3.22 | **5.99** | 4.54 | | |
| GT3 now | **5.30** | 3.02 | **5.42** | 4.62 | **5.72** |
| GT3 before, longest time off the road | 0.40 | 0.00 | 0.00 | | |
| GT3 now | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |

With the roadster, the stranger was also hit from behind twice, with the seeds 501 and 801, which may never happen. With the GT3 that never happened, but its middle one of the seeds 101, 201 and 501 is now 5.30 m/s, so it breaks the limit of 5 m/s that it kept before. All its contacts above 4.5 m/s were with the stranger, most of them side by side.

**The drivers were the second fault.** In each of the races below the brakes worked, with 10 to 12 m/s², and the control unit had the speed right to 1.5 m/s:

- **Race 531:** the stranger had spun, stood 8.4 m beside the middle of the road, and drove back across it at walking pace. A driver came at 20 m/s, meant to pass where there had been room, and pressed the pedal fully only 0.3 s before the hit, at 14.45 m/s.
- **Race 819:** before the bend at 2100 m, a driver came up to the stranger 12 m/s too quick, and braked fully all the way into it. Race 506 of an earlier trial was the same, at 7.70 m/s.
- **Race 727:** the stranger hit a driver in the first bend, who spun and was off the road for 1.3 s. Whether another driver could have avoided that is open.
- **Tried and out** (`b269836`, taken back in `2a6c5bb`): a way whose next bend comes too soon for the brakes cost more. It kept everybody on the road, but broke two other limits. That was with the old ABS.

**The drivers, mended on 2026-12-27.** What they do now stands in [M4-OPPONENTS.md](M4-OPPONENTS.md), and what it costs in duels in [RACECRAFT.md](RACECRAFT.md). The same 500 races with them:

| Seed | 101 | 201 | 501 | 701 | 801 |
|---|---|---|---|---|---|
| Roadster, hardest contact in m/s, 5 allowed | 3.46 | 4.32 | 3.87 | 4.09 | 4.04 |
| Roadster, longest time off the road in s, 1 allowed | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| GT3, hardest contact | 4.41 | 3.47 | **5.74** | 0.00 | 4.05 |
| GT3, longest time off the road | 0.64 | 0.00 | 0.00 | 0.00 | 0.00 |

Nobody hit the stranger from behind. On the Rabenkamm, opponents still drove into a stranger who braked hard or stood in the way. What was changed for that on the same day, and that it hasn't passed the 500 races yet, stands under "Strangers who brake or weave" in [M4-OPPONENTS.md](M4-OPPONENTS.md).

**The GT3 doesn't pass `tools/check_setups --all`,** and didn't before the ABS was mended. `ci.sh` only drives the roadster's setups. In four of its checks (`simlab abs`, `simlab traction`, kerbs, and laps without practice), 75 of 189 setups missed a limit before, and 83 do now, counted before the few misses that `check_setups` allows. The new ones are over kerbs, 39 instead of 4: it stops sooner there than before, in 7.32 m instead of 7.40 m, but a smooth kerb, by which that is judged, gained more. Elsewhere it got better: 17 instead of 19 run wide without practice, none instead of 7 lock a wheel with both pedals down in a bend, and none instead of 28 lose the car's speed. A few setups also spin without aids sooner than the check allows. Standard passes all of it. With the roadster, two random setups miss a limit by a little, before and after. On 2026-12-27 those that fail of 173 were these two, and both did so already in `c3909df`, before the ABS was mended:

| Roadster's setup | Bars | Springs | Locking on, off | Brakes | Final | What it misses |
|---|---|---|---|---|---|---|
| `random-58` | 8000, 5000 | 34500, 33800 | 25%, 10% | 68% | 4.3 | With the left wheels on gravel at 100 km/h, a key locks a wheel: slip 0.54, where setups may have 0.50 |
| `near-111` | 10000, 4000 | 22500, 35800 | 35%, 45% | 70% | 4.1 | With traction control on asphalt it drives 57.27 km/h after 3 s, where setups need 57.78. It was 57.32 before |

None are open besides these.
