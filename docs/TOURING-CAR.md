# A touring car

Status: a plan. Nothing is built yet. Section 9 has what was decided overnight on 2026-12-27, for the owner to confirm.

## Overview

A third car: a small front-wheel-drive racing car with a two-litre turbo engine, of the kind that races in TCR, under a name that anybody may use.

1. **The name is "Touring Car".** TCR is a brand, and its owner's rules name sim racing among the rights it keeps. "Touring car" is an ordinary word. Section 1 has what other games do.
2. **Front-wheel drive is the work.** The physics drives the rear wheels only. A trial with 74 new lines in 11 files drives the front ones, and the roadster and the GT3 car stayed the same to the last bit. So best times and lines can stay.
3. **It sits between the two.** A rough touring car laps the Falkenbruchring in 102.2 s. The GT3 car takes 92.7 s and the roadster 115.7 s.
4. **It feels different from both.** It never slides under power, and runs wide instead. Lifting turns the nose in, and the inner rear wheel leaves the road.
5. **Steps 1 to 3 need nothing else.** Races wait for step 4 of the [GT3 car](GT3.md), and the model for its step 5.

## 1. The name

Looked up on 2026-12-26 and 27. This is no legal advice, and "nothing found" doesn't prove that nobody has a right.

| Name | What it is | Rights, as far as found | Fit |
|---|---|---|---|
| **TCR** | The class that is meant | WSC. Page 1 of its [rules for 2026](https://europe.tcr-series.com/pdf/2026_TCR_Tech_Regulations.pdf) claims the brand, sim racing included, and it [acts against use without a licence](https://www.autosport.com/national/news/the-fundamental-question-behind-the-current-row-over-use-of-tcr-cars-in-the-uk/10683917/). Sure. | Not without a licence |
| **Touring Car** | The ordinary word for racing cars made from road cars | No owner found. Fairly sure. | **Recommended** |
| **Tourer** | The same, shorter. A [pack of invented cars](https://www.onlineracedriver.com/2023/01/03/vrc-tourers-pack-released-for-assetto-corsa/) for Assetto Corsa is called Tourers. | No owner found. Fairly sure. | Good, but in English also an open car of the 1920s |
| **TC** | Short for touring car | No owner found, but [SRO](https://www.sro-motorsports.com/tc-america) and [Creventic](https://www.24hseries.com/classes) have classes called TC. Not sure. | Possible, but says little |
| TCX, TCA | Classes of SRO | Not found. Not sure. | No: SRO's TCX is a rear-wheel-drive coupé |
| NGTC | The rules of the British championship | Not found. Not sure. | No: another class |
| Super Touring | Cars of the 1990s, two litres without a turbo | Not found. Not sure. | No: another car |
| Gr.4 | A class of Gran Turismo | Sony's own invention | No |

**What the owner most likely remembers is "Touring Car".** iRacing had four such cars before it had the licence, and called their series the [Touring Car Challenge](https://coachdaveacademy.com/tutorials/iracing-guide-turn-touring-car-challenge/). With the licence, in 2024, it became the [TCR Virtual Challenge](https://www.iracing.com/iracing-and-wsc-announce-partnership-to-bring-tcr-to-iracing/). GRID Legends calls the discipline [Touring](https://www.ea.com/games/grid/grid-legends/news/car-list). I found no other free name for this class that several games share.

**The name is in one place:** the `name` in the list of cars, `game/settings/src/all/cars.rs`. Everything that players see takes it from there. The file is `touring.car` and its folders for laps and setups are `touring`, whatever the name will be. So another name costs one line, and no lap is lost.

Neither the game nor its pages say "TCR", also not as "like TCR". This plan does, to say what is meant.

## 2. Where things stand

Read in the code at 5e594a0. Measured with a rough car file in a copy outside the repository, built without proofs.

### What works without a change

Tyres, chassis, contact, tow, sound (four cylinders), laps, setups, changing the car, power steering, and grip and size from the car: steps 1 to 3 of the GT3 car did that work. `sim/powertrain/src/all/friction.rs`, which has the differential, knows no axle.

### Where rear-wheel drive is built in

| Where | What | What the front needs |
|---|---|---|
| `sim/powertrain/src/all/driveline.rs`, `gearbox.rs` | The rear axle turns with the gearbox, and the front one rolls freely. Speed for shifting comes from wheels 2 and 3. | The axle from the car, for joints, brake share, free wheels and `drive_torque` |
| `sim/car_file/src/all.rs` | No key for it | `front_drive = 1` in `[powertrain]`. Without it, the rear. So no existing file changes, and neither does its number. |
| `sim/aids/src/all/drive.rs` | Traction control watches wheels 2 and 3, and helps when the tail is out | The front wheels, and no rule for the tail |
| `sim/aids/src/all/reference.rs` | The car's speed comes from the front wheels, as the ones that aren't driven | The rear wheels |
| `sim/aids/src/all/brakes.rs` | Takes the engine's torque off the rear axle | Off the front one |
| `sim/sim/src/all/compose.rs`, `info.rs` | The aids and the road's push count the rear wheels | The driven ones |
| `sim/driver/src/all/limits.rs`, `control.rs` | The computer's driver spends the rear tyres' grip on the throttle | The front ones' |
| `sim/chassis/src/all/dynamics.rs` | `rack_force` has no part from the drive | What pulls at the wheel under power, section 5 |
| `game/input/src/all/shifter.rs`, `rumble.rs` | Shifts by the rear wheel's radius. Traction control shakes for the rear wheels. | The driven ones, from `CarInfo` |
| `game/setups/src/all/words.rs`, `tools/check_setups` | Help texts for a car whose tail comes out under power | Texts of their own, section 5 |
| `simlab`, `simlab/check/handling.py`, `simlab/bench`, `game/input/lab` | Launch, top speed, long slide, power slide and the second model in Python drive the rear wheels | The driven axle, and other ways to start a slide |
| `game/view/src/all/coupe.rs` | A made-up body is closed if its grip grows with the square of the speed by more than 0.001 | This car has 0.0010, so it needs a better sign |

### The rough car, measured

| | Roadster | GT3 | Rough touring car |
|---|---|---|---|
| Lap by the computer's driver | 115.7 s | 92.7 s | 102.2 s, never off the track |
| 0 to 100 km/h | 5.6 s | 3.1 s | 4.5 s with traction control, 5.8 s without |
| **In a steady bend of 60 m, third gear, no aids:** | | | |
| Lifting: the bend gets tighter by | 27 to 37% | 21 to 25% | 21 to 26% |
| Full throttle: the bend changes by | -7 to +15% | -21% | -30%: it runs wide |
| Full throttle: the tail comes out by | up to 22° | 1° | 0.5° |
| A quarter of the brakes: the tail comes out by | 13 to 16° | 3 to 4° | 9 to 14° |
| Inner rear wheel in the air | never | never | nearly always on the brakes, and mostly when lifting |

The bends are taken at 85 and 95% of each car's grip.

What the trials showed:

- **The other two cars don't change.** `simlab hashes` gives the same numbers for both, with and without the change.
- **The front does all the work.** In the middle of a bend the front tyres use 80 to 100% of their grip and the rear ones 40 to 50%. So the front treads reach 132 °C while the rear ones stay at 59 °C, and laps get slower by up to 1.1 s.
- **Traction control chokes the car in a tight turn.** With a full stick and full throttle it falls from 60 to 30 km/h within 3 s. Without traction control it speeds up to 93 km/h. I haven't found the cause. On a keyboard that would be every hairpin.
- **The brakes belong further in front.** With 74% there, as first guessed, the car turned round by 57° on half grass. With 84% it is 32°, and the lap is 0.4 s quicker. By hand, the front carries 87% of the weight at 1.5 g.
- **More locking under power means less running wide,** the reverse of the other two cars. With 5% locking the bend opens by 39%, with 35% by 31%, with 60% by 29%. But a lap takes 0.4 s less with 5% than with 60%.
- **The help for catching a slide has nothing to catch.** 17 of the 23 checks that fail in `game/input/lab` begin with a slide under power, which this car can't do.
- **Twelve can race.** In five short races they touched once. They change their mind 5.5 times a minute in three of the five, where 4 are allowed, as the GT3 car did.
- **All in all,** 19 of `simlab`'s checks fail, 23 of 277 in the input lab, 4 of the laps', 2 of the steering wheel's, 2 of the kerbs' and 7 of `handling.py`. Most expect a car that is driven at the rear, or have the GT3 car's limits. Real are: traction control in a turn, the treads' heat, a rim that swings by itself in 2 of 24 cases, and stops on grass that go 2.7 m aside.

## 3. The car

**Our own invention:** a five-door hatchback with wide arches, a splitter and a small wing on the edge of the roof or boot. No badge, and nothing that recalls a real make.

Published figures are from the [Audi RS 3 LMS](https://www.audi.com/en/audi-rs-3-lms-2022-14824/technical-data-audi-rs-3-lms-14828), the [Hyundai Elantra N TCR](https://en.wikipedia.org/wiki/Hyundai_Elantra_N_TCR), the [rules for 2026](https://europe.tcr-series.com/pdf/2026_TCR_Tech_Regulations.pdf) and a [thesis on the Honda Civic TCR](https://webthesis.biblio.polito.it/8786/1/tesi.pdf). They say what is usual. No single car is copied.

| | Starting value | From |
|---|---|---|
| Mass | 1305 kg with driver and fuel, 61% on the front axle | 1265 kg with driver and at least 59% (rules), and an estimated 40 kg of fuel |
| Size | 4.60 m long, 1.95 m wide, wheelbase 2.70 m | 4.65 m and 2.67 m (Audi), 4.71 m and 2.75 m (Hyundai), 1.95 m at most (rules) |
| Engine | Four cylinders, 2.0 l, turbo, 250 kW and 420 N m, limit 6900 rpm | 250 kW at 6250 rpm and 420 N m at 2500 rpm (Audi). The limit is an estimate. |
| Gearbox | 6 gears, sequential, a shift takes 50 ms | 6 gears (both). Ratios and time are estimates. In sixth, 6900 rpm are 235 km/h. |
| Differential | Plates, preload 80 N m, locking 35% under power and 15% off it | Plates with adjustable preload (Audi). The values are estimates. |
| Tyres | Slicks, 0.65 m high and 0.27 m wide, the same at all four wheels | 27/65-18 (Audi), 0.675 m and 0.28 m at most (rules) |
| Grip | About 1.45 times the load on the wheel | Estimate: a little less than the GT3 car's |
| Downforce and drag | 0.52 in front and 0.38 at the rear, drag 0.58, in N/(m/s)² | About 0.88 with 57% in front, and 0.58 (thesis, by computer) |
| Springs and bars, front and rear | 105 and 140 kN/m, 15 and 75 kN/m | Estimate: stiff at the rear, so that the car turns |
| Brakes | 9.5 kN m, 84% in front | Discs of 378 and 272 mm (Audi). By hand, and tried. |
| Power steering | 35% for the hands | Electric (Audi). The value is an estimate. |

At 250 km/h the air presses with 4.3 kN, a third of the weight. For the GT3 car it is 9.2 kN.

**Is 102 s right?** In a [qualifying session at Zandvoort in 2024](https://resultscdn.getraceresults.com/2024/Circuit%20Zandvoort/Voorjaarsraces/Supercar%20Challenge%20pb%20Hankook%20-%20Qualifying%202%20-%20per%20class.pdf) the best TCR car was 10% slower than the best GT3 car. Here that would be 102 s. So the grip, which is an estimate, is about right.

**No figures found** for the tyres' grip, the springs, 0 to 100 km/h and top speed. As for the GT3 car, the file says of each value whether it is a source, a calculation or an estimate.

## 4. In and out

**In:** front-wheel drive with its aids and its pull at the steering wheel; the car; choosing it; time trial, laps and ghost; the eight values of a setup, with a steady and a lively one, and their own help texts; then races against up to 11 opponents in the same car, a server with this car for everybody, a model with a cabin, and its sound.

**Out, for now:** races with several classes, four-wheel drive, a wing as a setup value, downforce that depends on ride height, a lag of the turbo beyond what the torque curve has, pit stops, damage, liveries.

## 5. Design

### Which wheels are driven

- **One value in `PowertrainParams`,** read from `front_drive` in the car's file. The driveline, gearbox, aids and computer's driver ask for the driven axle and the free one, and nobody tests for a car's name.
- **`CarInfo` gets it too,** for shifting and rumble. A kept lap holds a `CarInfo` (`game/laps/src/all/head.rs`), so a file without it means the rear.
- **The other cars stay the same to the last bit.** So no order of additions changes for them, and nothing is added that is zero for them: adding 0 turns -0 into 0, which is another number to `simlab hashes`.

### Pull at the steering wheel

Under power, a front-driven car pulls at the wheel when the two front wheels push unequally, which the locked differential makes them do in every bend.

- **`steering_offset` in `[chassis]`:** how far the driving force acts beside the axis that the wheel is steered about, in m, 0 if missing. The rack gets the difference of the two driving forces, times this, divided by `steering_arm`.
- **How much:** by hand, in third gear with full torque the differential holds back 890 N m, which is 2.7 kN between the wheels. With 0.04 m, an estimate, that is 0.8 kN at the rack, where a fast bend has 3.5 kN. Clearly felt, but not a fight. It goes through the power steering and the limiter of the motor like every other force.
- **It moves no car,** since the rack's force only goes to the hands. So it can be tuned later without touching a lap.

### Traction control and ABS

- **They stay available,** as for the other two cars: this is a game's help and not the class's rules, which allow neither (ABS only in long races).
- **Traction control in a turn** has to be repaired first, and the cause found, not only its limit raised. Done when full stick and full throttle never make the car slower than without it by more than a few km/h.
- **ABS** takes the car's speed from the rear wheels under power, and one of them is often in the air. An unloaded wheel says little about the speed, so the test drives with one lifted.

### Heat of the tyres

One `[tyre_heat]` serves all four tyres, and stays that way. Fronts that run hot and rears that stay cool are true to such cars. The values are tuned so that the front stays within the full grip on a clean lap at the limit, and overheats when somebody slides it. Only if that can't be had, the section may exist once for each axle.

### Setup

The eight values stay. What changes with the driven axle:

| | Rear-wheel drive | Front-wheel drive |
|---|---|---|
| Locking on the throttle | More: it runs wide out of corners | More: it pulls itself through the corner, and tugs at the wheel. Less: it runs wide sooner. |
| Rear bar | Stiffer: the tail helps to turn. Softer: earlier on the throttle. | Stiffer: it turns better, and the tail comes round when you lift. Softer: calmer. |
| "It runs wide when I get on the throttle" | Less locking | More locking, then a stiffer rear bar |
| "The tail comes round on the throttle" | Softer rear bar | Not there. In its place: "The tail comes round when I lift". |
| The first of the two limits in `[setup]` | Where a slide under power can still be caught | Where a slide from lifting can still be caught |

`tools/check_setups` has each of these sentences with the number that it is about, so it finds a text that says the reverse of what the car does.

### The body that is made up

`coupe.rs` tells a racing car by its downforce, which fails here. A car with slicks is one instead: it holds more than 12 m/s² in a slow turn, where the roadster holds 9.4, this car 13.2 and the GT3 car 13.9. The roof goes further back for a front-driven car, so that it looks like a hatchback and not like the GT3 car.

### Races, server, model and sound

As for the GT3 car, whose steps 4 and 5 make them ready for any car: `falkenbruch.touring.line`, `car = touring` in `server.txt`, `assets/cars/touring.py`, `touring.model`, and a voice with four cylinders, a turbo's whistle and gears that whine.

## 6. Steps

One branch for each step, each on its own useful and safe to merge. After every step `ci.sh` and `game/check.sh` pass.

| Step | Needs | Work | Done when |
|---|---|---|---|
| 1. Front-wheel drive | **Nothing** | The table in section 2 down to `rumble.rs`: driveline, gearbox, key, aids, computer's driver, `CarInfo`, shifting, rumble. The pull at the steering wheel. | `simlab hashes`, `physics check` and `races rules check` say the same as before for both cars, so no best time ends. All proofs pass. The roadster's file with `front_drive = 1` drives, shifts, brakes and turns in tests of its own. |
| 2. The car | Step 1 | `touring.car` with a reason for each value; `simlab`, `handling.py` and the input lab ask for the driven axle; traction control in a turn; heat; steady and lively setups, their limits and texts | `tools/check_car` and `check_setups` pass for this car, and nothing changes for the others. Each limit that differs says why. The lap is between 100 and 104 s. |
| 3. Choosing, and **first test drive** | Step 2 | A line in the list of cars, the made-up body | It can be chosen, with its own laps, ghost and setups. The owner has driven it and says what to change. Steps 2 and 3 repeat until it feels right. **Then the size is fixed.** |
| 4. Races and server | Step 3 and **GT3 step 4** | Line, opponents, the server's `car` | `check_races` keeps its limits with this car. `online.py` joins a server that has it. |
| 5. Model and sound | Step 3 and **GT3 step 5** | `touring.py`, `touring.model`, the voice | First a grey shape to accept, then the whole. `tools/looks` has pictures of it, and the other cars' don't change. |
| 6. Finish | Steps 4 and 5 | `CONVENTIONS.md`, `M4-OPPONENTS.md`, `NEWS.md`, the page on itch.io | Merged. The release and the owner's server need their own go-ahead. |

Until step 4, the opponents and servers have the cars that they have then, as with the GT3 car after its step 3.

**To try in the first test drive:** the slow bend at 2150 m: brake late, lift as you turn in, and wait before the throttle. The fast ones at 200 and 1500 m, once with a lift in the middle. A start with and without traction control. A lap by keyboard. Does it pull itself out of a bend, or does it only run wide? Is it fun, although it never slides under power? With a steering wheel: is the pull under power too much?

### What touches the same files

| Work | Files | What to do |
|---|---|---|
| GT3 step 4 | `game/src/racing.rs`, `net`, `server/src/files.rs`, `tools/server/pack`, `simlab/race`, `sim/racecraft`, the line files | Steps 1 to 3 stay out of all of them. |
| GT3 step 5 | `assets/cars`, `tools/looks`, the cockpit camera | Its scripts should take the car as an argument, so that step 5 here adds a file. |
| The second track | `content/tracks/*.line`, one for each track and car; `simlab/race`; the start screen; `ci.sh`; `tools/looks` | Whoever merges second makes the missing lines: with three cars and two tracks they are six. |
| Race rules | `sim/race`, `sim/racecraft`, `race_page.rs`, `net/wire` | Only step 4 here touches them, and only by its line and numbers. |
| `ci.sh`, `simlab/src/estimate.rs`, `garage::expected` | Everybody adds lines | Keep the additions small, and merge often. |

## 7. Tests

What is new, and which mistake it finds:

| Test | Mistake | Kind and time |
|---|---|---|
| The roadster's file with `front_drive = 1`: the engine turns wheels 0 and 1, the rear ones roll freely, shifting goes by the front | A place that still means the rear wheels | Unit tests in each package, no time to speak of |
| `simlab hashes` for both existing cars | A change to them that nobody wanted | Exists, seconds |
| Full stick and full throttle at 40 and 60 km/h, with and without traction control | The choking of section 2 | A row in `simlab hills`, under 1 s |
| Lift in the middle of a bend: the nose turns in, and the slide can be caught within 0.15 s | A car that spins when one lifts, or a filter that countersteers too late | In the input lab, in place of the slide under power, under 2 s |
| The rack's force with more push left than right | The wrong sign, which would make the wheel fight the driver | A unit test |
| A lap file without the driven axle is read | Lost laps | A unit test |

**Each is tried once with the mistake planted:** the free axle swapped with the driven one, the sign of the pull reversed, the key misspelt in the file.

**How long the checks take:** `tools/check_car` for a third car took 84 s here, with the PC more than twice as busy as it has threads, and 330 s of computing in all. `ci.sh` runs it beside its other steps, but it takes 3 minutes today, and this can add more than the 10 s that are allowed without asking. Step 2 measures it on a quiet PC. `check_setups` with this car runs by hand, when the car changes, as for the GT3 car.

## 8. Risks

- **It may only run wide.** The first test drive decides. What helps, in this order: a stiffer rear bar, more locking under power, brakes further back, more grip in front.
- **Something still means the rear wheels** and no test notices, since the game works. That is why step 1 looks through every place that names wheels 2 and 3 or `rear.wheel_radius`, and not only through the table above.
- **The pull at the wheel with a strong motor.** The limiter of [M3](M3-WHEELS.md) holds it like any other force, but nobody has tried a real wheel yet. It begins small.
- **Estimates:** grip and springs. The lap time against the GT3 car is the only check from outside.
- **Two people build at once.** Steps 1 and 2 touch `simlab` and `ci.sh`, as do three other branches.
- **The trial isn't in the repository.** Its car's values are in section 3, and its change is small enough to write again, with proofs this time.

## 9. Decided overnight, for the owner to confirm

The owner asked for the car, under a free name. On the night of 2026-12-27 they were asleep and wanted the recommendations to be taken:

1. **The name is "Touring Car".** Otherwise: "Tourer" or "TC". It is one line to change.
2. **The body is a five-door hatchback.** Otherwise: a saloon with four doors, whose boot carries a larger wing.
3. **ABS and traction control stay available.** Otherwise: neither, as in the real class.
4. **Steps 1 to 3 are built now, beside the GT3 car's steps 4 and 5.** Otherwise: all of it once the GT3 car is finished.
5. **`ci.sh` checks this car in full, also if that takes more than 10 s longer.** Otherwise: only by hand when the car changes, which finds a mistake in shared code later.
