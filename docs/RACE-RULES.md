# Race rules

Status: a plan. Nothing is built yet.

## Overview

Races get a judge: it says who gained by leaving the road and who drove into whom, shows flags, and adds seconds to the result. It is a part of the race itself, so it works alone, on a server and in a recording, on any track and with any car.

1. **It only judges clear cases.** A wrong penalty is worse than none. In trials it found 4 of 22 hard hits by a driver who looks at nobody, and blamed the wrong car in 1 of 101 hits on one that braked for nothing. Everything else is a racing incident, and nothing happens.
2. **So protection comes before punishment.** Whoever drives the wrong way, stands on the road or keeps hitting others becomes see-through: nobody can touch them. That needs no blame, and it helps most against strangers.
3. **A penalty is time,** since there is no pit lane. It is added at the finish and shown at once.
4. **Shortcuts are no problem on the Falkenbruchring today.** In 545 tries to cut a bend or run wide with the roadster, none was worth more than 0.03 s. The rule is still needed for other cars and tracks, and it is the most reliable one.
5. **The computer's drivers keep the same rules.** They are judged by the same code, make room under a blue flag, and don't attack under a yellow one.
6. **Everybody can choose:** off, warnings only, or penalties. A server's owner chooses for all who play there.
7. **Qualifying is mostly there already.** On a server, the best lap of practice decides the grid today, but nothing says so. Alone, it is a new choice for the place at the start.

## 1. Where things stand

Read in the code at 5e594a0.

| | Now |
|---|---|
| Start | The race holds all cars on the brakes until the lights go out, so nobody can start too early |
| Leaving the road | Makes the lap invalid in `sim/timing`. In a race that changes nothing. |
| Shortcuts in a race | A lap counts if the car went through every sector's start, in order and without a jump of more than 5 m in a tick. **What it does between two sector starts isn't looked at.** The Falkenbruchring has two of them, about 1.2 to 1.9 km apart. |
| Contact | `Together::touches` gives both cars and the speed of each blow of 0.5 m/s or more, for the last tick. Nobody keeps it, apart from tests. |
| See-through cars | `Presence::Apart` exists for each car: no contact and no tow. A server uses it in practice for cars that were put back, until they are 8 m clear. A race uses it for all cars or none. The packets already have the mark for each car. |
| The computer's drivers | Defend one lane before a bend, **also against somebody who laps them.** They already get round cars that stand, brake hard or come the wrong way (`races rude`). |
| Grid | Alone: back, middle or front. On a server: by the best valid lap of practice, then those without one, then the computer's drivers. |
| Result | By laps, then by time. The results open 3 s after the last person is home, and places can't change by anything but driving. |
| Display | Starting lights at the top in the middle, place, lap and gaps on the left, a notice of up to three lines. No sound but cars, wind and tyres. |
| Recording | The race's start and what its people did. The race is driven again from that, so whatever belongs to `sim/race` is in it by itself. |

### Measured for this plan

With stock Rust, in a copy outside the repository, with the roadster. A judge of about 200 lines watched races from outside, and its numbers were set by looking at the same trials. **So they are too good, and step 1 has to repeat them with other seeds.**

**Leaving the road.** The computer's driver took lines that go up to 12 m beyond the road at each of the 11 bends, on the inside, on the outside, over both, and at the exit only.

| | |
|---|---|
| Tries that left the road with all four wheels | 545 |
| Best gain against the same driver on the road | 0.03 s |
| Clean cars that beat the reference of the next section over 300 m | By 0.17 s at most, in 18,952 stretches of 52 races |
| The owner's four recorded races, 10 minutes in all | One moment off the road, after which they were put back. Clean stretches beat the reference by 0.05 s at most. |

Grass has 0.4 of the grip and slows the car, and walls on both sides leave no way across the infield. What wasn't tried: the GT3 car, and lines that only a person would think of.

**Contact.** Blows of 3 m/s and more, from behind unless it says otherwise.

| Trial | Who is to blame | Hits | Judged |
|---|---|---|---|
| Somebody who looks at nobody, among 11 of the computer's drivers, 24 races of 2 laps | They are, when they hit from behind | 22 | 4, all right |
| The same races, hits with a computer's driver behind | Mostly nobody: beside each other, or cut up at the start | 20 | 0 |
| A careful stranger, 24 races of 2 laps | Nobody | 6 | 0 |
| A car ahead brakes hard for nothing | The car ahead | 101 | **1, wrong** |
| A car ahead moves over in front of the other | The car ahead at first. Whoever hits it more than 1 s later has had time to brake. | 27 | 9, all of the later kind |
| A car ahead is just slow | The car behind | 12 | 5, all right |
| The owner's four races | | 2 | 1: they drove into somebody at 3.4 m/s, who lost no place |

So the judge misses three of four, mostly in the first laps, where there is nothing to compare with yet, and where cars brake for each other. That is the price for being right.

## 2. In and out

| | | Why |
|---|---|---|
| Time gained off the road | In | The surest rule, and it needs nothing from the track |
| Contact from behind | In, clear cases only | The one that people get angry about |
| See-through cars | In | Works without blame, also for strangers |
| Blue flag | In, as information | It is exact, and the computer's drivers block today |
| Yellow flag | In, as information | Warns of a car that can't be seen yet |
| Qualifying | In, as a later step alone. On a server only its name. | Makes the place at the start one's own |
| Penalties as time | In | Can be worked out exactly, and needs no pit lane |
| Contact from the side, forcing off, weaving, blocking | **Out** | A program can't tell reliably who left too little room. They stay racing incidents, and see-through helps against the worst. |
| Passing under a yellow flag | No penalty | Whether a pass had begun before is a matter of opinion |
| Giving a place back | Later | Leaving the road costs places here instead of gaining them. Step 1 counts on each track whether it happens. |
| False starts | **Out** | The cars are held. Letting them go would only add a way to fail. |
| Driving through the pits, or stop and go | **Out** | No pit lane. Slowing down on the track as a penalty is dangerous, and hard to check. |
| Damage | **Out** | A blow costs time already. With damage, the one who was hit would pay for what no judge can decide. |
| Pit stops | **Out** | No pit lane, no fuel, and tyres last for a race of this length. They belong to longer races, in [IDEAS.md](IDEAS.md). |
| Safety car, disqualification, points | **Out** | For leagues and championships |
| Race control by a person | A plan of its own | As [BROADCASTING.md](BROADCASTING.md) says. Section 3 leaves the door open. |

## 3. Design

### The judge

A new crate `sim/stewards`, below `sim/race`. It knows only `math` and `types`, and gets for each tick what it needs of each car: progress, place on the track, speed along it, the angle it slides at, whether it is off the road, and the blows between cars. It gives back rulings.

- **Why a crate:** `sim/race` has about 970 lines, near the limit. And a judge without cars can be tested with made-up ones.
- **Why inside the race:** the race alone decides about a race. So its state is in `Field` and in its hash, and a recording replays the rulings by itself.
- **It never asks for a practised line,** so it works on a server without the computer's drivers. It never counts on walls, on a number of sectors or on a length of 3.96 m: a car's length comes from its body.
- **The physics doesn't change.** `PHYSICS`, best laps and the time trial stay as they are. `racecraft::RULES` changes, so older recordings of races can't be played any more.

### Time gained off the road

| | |
|---|---|
| Begins | When no wheel is on asphalt or kerb, as `sim/timing` says it |
| Ends | 300 m after the car is back, so that a better exit counts too |
| Measured | The time from 100 m before the place where it left the road to that end |
| Compared with | The least time that any car of this race took for each piece of 20 m of that stretch, without having been off the road in the 3 s around it. Pieces driven in the first 1,000 m after the start don't count, since cars still gather speed there. |
| Gained | If it was faster than that by more than 0.3 s |
| Penalty | Twice the gain, rounded up to whole seconds, but at most 5 s more than the gain. So 0.4 s cost 1 s, and a jump across the infield that saves 30 s costs 35. |

The sum of the best pieces is quicker than any real lap, so somebody has to be faster than everybody together to be judged.

**Where it could be wrong, and what is done:**

- **A tow** makes a clean car quicker, but so it did for whoever set the reference. The most that clean cars gained was 0.17 s, so 0.3 s leaves room.
- **No reference yet:** in the first lap, or if nobody else is as quick. A piece that nobody has driven counts as driven at 100 m/s, so only a jump across the infield is judged there.
- **Pushed off:** no ruling if the car was hit in the 2 s before it left the road.
- **A slow player who gains against their own pace** isn't judged, since they are still slower than the best. The lap is invalid, as today.

### Contact from behind

Judged 3 s after the blow. **All of these must hold,** or it is a racing incident:

| | Condition | It keeps out |
|---|---|---|
| 1 | The blow was at 3 m/s or more | Leaning on each other. Online the other car is shown up to 235 ms ahead of what is known, and braking alone makes an error of 2.3 m/s in that time. |
| 2 | Middles more than 0.7 of a car's length apart along the track, and less than 1.5 m across it | Side by side, corner to corner |
| 3 | They weren't beside each other in the last second | Two who fight for a bend |
| 4 | The car ahead didn't come more than 0.7 m towards the other's lane in the last second | Moving over in front of somebody |
| 5 | The car ahead was on the road, not sliding, not just put back, and faster than 5 m/s | Spins and obstacles |
| 6 | It was no slower than 0.85 of what others drive there: the middle one of at least two others, by the last time each was there | Braking for nothing |
| 7 | Neither was hit by a third car in the last 1.5 s | Being pushed into somebody |
| 8 | Both were racing, and the lights went out 8 s ago or more | The start, and the lap after the finish |

| Then | |
|---|---|
| The other car lost a place, left the road, spun or was put back within those 3 s | 5 s |
| It lost nothing | A message, and no time |

**What is known to be wrong:** a car that brakes for nothing close to a real braking zone looks as if it braked early. Condition 6 let 1 of 101 through. At 0.9 it is none, but then a careless driver is judged in 2 of 22 hits and not in 4. Step 1 decides with more trials.

### See-through cars

A see-through car can't touch anybody, gives no tow and gets none. In the picture it is as the game draws such a car on a server today.

| Why | From | Until |
|---|---|---|
| Drives the wrong way | After 2 s, faster than 3 m/s | It drives the right way again, faster than 10 m/s, and is 8 m clear of all others |
| Stands or crawls on the road or on the grid, slower than 3 m/s | After 5 s | The same |
| Has hit others from behind at 3 m/s or more for the third time, whether judged or not | At once | The end of the race. Losing the tow is all that it costs, so it needs no proof of blame. |

In 24 races of the driver who looks at nobody, one reached the third hit. In the owner's four races they had two, both in the same race.

### Flags

| Flag | Shown to | From | Until |
|---|---|---|---|
| Blue | Whoever is about to be lapped | A car that has more metres in the race is less than 1.5 s behind on the road | It is past, or more than 2.5 s behind |
| Yellow | All who are less than 300 m before the place, on the road | A car there stands, crawls, slides, or drives the wrong way for 0.5 s, 20 s after the start or later | It has driven normally for 1 s, or was put back |

Neither has a penalty. Both are exact, but a yellow flag can come for somebody who only drives slowly: slower than 8 m/s, or 0.35 of what others drive there. In 52 races that happened 10 times.

**The driver who is concerned** also sees "Wrong way".

### Penalties and the result

- **The order on the road stays what it is.** Behind the name stands "+5 s", so everybody sees it before the end.
- **At the finish** the seconds are added to the time. Finished cars then go by laps, then by time with penalties, then as today. So a penalty never puts anybody behind a car that was lapped.
- **Until all are home,** a place can change when somebody else finishes. The page of results says "provisional" until then.
- **The results open 3 s after the last person is home,** as today. By then every blow has been judged, since that takes 3 s too.
- **It adds up.** There is no limit, but after the third hit a car can't hit anybody.

### States

**A blow:**

| State | Becomes |
|---|---|
| New, in the tick of the first touch | Open, or dropped if one of the conditions doesn't hold. Another touch of the same two within 1 s belongs to it, and the hardest one counts. |
| Open for 3 s, and waits for what the other car loses | Ruled, with time or a message. Dropped at once if the car behind leaves the race. |
| Ruled | Stays in the list of rulings |

**A stretch off the road:**

| State | Becomes |
|---|---|
| On the road | Off, when no wheel is on it |
| Off | Back, once a wheel has been on it for 1 s |
| Back | Off again, and it goes on as one stretch. Judged after 300 m, or at the finish by what was driven until then. Dropped if the car is put back or out. |

**Special cases:**

| What happens | What the judge does |
|---|---|
| Rules are off | Nothing, and the race is as today to the last bit |
| Contact is off on a server | No blows. The rest works. |
| Both cars hit each other from behind in a pile | Each pair is judged alone, and condition 7 drops most of them |
| Who hit is out, away or put back | A time already given stays. If they never finish, it doesn't matter. |
| Who was hit is out or away | That counts as a loss |
| Who hit finishes within the 3 s | Is judged all the same, before the results open |
| Somebody's connection breaks | As today: hands off after 250 ms, then off the road after 5 s. **A blow while hands are off isn't judged,** against neither. |
| A car faults | As for being put back |
| A computer's driver drives a person's car after the finish | Isn't judged |
| All cars but one have left | It goes on, and there is nobody to judge |
| Two rulings in the same tick | By the number of the car that is ruled against, contact before leaving the road |

**In a tick:** orders, the cars' step, faults, progress and finishes, **the judge,** putting back, phase, order. The judge comes after the finishes, so that it knows who is home, and before putting back, so that it sees where a car was.

### The computer's drivers

- **They are judged like people.** In 48 races none of the 23 hard hits with one of them behind was judged against them.
- **Blue flag:** they don't defend, don't pass back, stay on their lane, and lift a little on a straight until the other is past.
- **Yellow flag:** they don't begin to pass there.
- **See-through cars:** they go round them, as today round any car.
- **A penalty** changes nothing about how they drive.

### Strictness

| Level | Flags | See-through | Messages | Seconds |
|---|---|---|---|---|
| Off | | | | |
| Warnings | Yes | Yes | Yes | |
| Penalties | Yes | Yes | Yes | Yes |

- **Alone** it is a row on the race page: "Rules".
- **On a server** it is `rules = penalties` in `server.txt`, for all. The table of the server shows it.
- **The numbers can't be set.** They are tested as they are, and nobody could say what others do.

### Strangers on a server

Anybody can join, and there are no accounts. Seconds don't impress somebody who came to disturb, so see-through does the work: after three hits, or when somebody turns round or parks on the road, they can't touch anybody. Throwing people out needs somebody with that right, and belongs to race control.

### Broadcasters

- **The tower** shows "+5 s" beside the name, and a line tells of a ruling for 6 s: "Ben hit Anna: +5 s".
- **The map** shows a yellow stretch.
- **Nothing of BROADCASTING.md's steps 5 to 10** is needed for that, or begun.
- **Race control later:** a ruling says who made it, today always the judge. A person who adds or takes away one would give the race an order, which is recorded like those of its people. This plan builds nothing of it.

### What the driver sees and hears

| | |
|---|---|
| Blue and yellow flag | A panel at the top in the middle, where the starting lights are: the colour, and always a word, since not everybody can tell the colours apart |
| A ruling | A notice for 5 s: "You left the road and gained 0.4 s: +1 s", "You hit Anna: +5 s", "Ben hit you: +5 s for them", "You hit Anna. No penalty, but take care." |
| Seconds so far | Beside one's place, and beside each name in the table |
| Being see-through | A line under the place: "Others can't touch you" |
| Results | A column with the seconds and what for |
| Sound | Two short tones, one for a flag and one for a ruling, made like the other sounds. "Signals" in the settings has their volume. No voice. |

In a pause no tick runs, so nothing is judged, and notices wait too.

### Qualifying

**On a server** practice decides the grid already. The phase is called "Practice and qualifying" and the table shows each one's place on the grid.

**Alone** "By qualifying" is a fourth choice for the place at the start:

| State | Becomes |
|---|---|
| Race page | Qualifying, if chosen. Otherwise the race, as today. |
| Qualifying: the player is alone on the track, for a lap to get going and two that count | The grid, after the second one, or when they choose "To the grid". Race page, if they leave. |
| The grid: a table with all times | The race, or the race page |

- **The computer's drivers really drive theirs,** in the background: a lap to get going and one that counts, each alone on the track. That is about 0.35 s of computing for a lap, so 8 s for eleven, while the player needs four minutes. If they aren't done, the table waits.
- **No valid lap** means the last place. Equal times go by the number of the start.
- **It is an ordinary drive alone,** so its laps can be best laps. The race's recording has its grid and needs nothing new.

### Recordings, packets, settings

| Where | What |
|---|---|
| Race recording | The level, in a new version 2 of the format. The rulings come out of the race again. |
| News, 31 times a second | A byte for the own flag, and up to 4 yellow places of 2 bytes each. The longest news in its test today has 1,124 of 1,200 bytes. |
| Board | The level, each one's seconds, and the last 8 rulings, about 100 bytes. The longest board in its test today has 3,012 of 4,000 bytes. |
| Settings | `rules` in "Race", with `off`, `warnings`, `penalties`, `grid = qualifying`, and `signals` in "Sound" |
| `server.txt` | `rules`, and a missing line means the usual value |
| The server's log | A line for each ruling: names, kind, seconds |

## 4. Steps

One branch for each step. **Each can land alone:** until step 4 every race runs with the rules off, so nothing changes for players.

"GT3 step 4" is the step of [GT3.md](GT3.md) that brings races and the server to the second car. It is being built on branch `gt3-car-4`.

| Step | Work | Can start | Done when |
|---|---|---|---|
| 1. The judge | `sim/stewards`, and `races judge` in `simlab/race`, which watches races from outside: the trials of section 1 with new seeds, both cars, and a recorded race as a list of rulings. Also tracks without walls. | **Now.** New files, and single lines where GT3 step 4 works too. | No wrong ruling in 100 hits on a car that brakes for nothing, and none against one of the computer's drivers in 50 races. A planted jump across the infield is found each time. **If that isn't reached, contact only gives messages, and the owner is told.** The owner gets the list for their own races. |
| 2. The judge in the race | `sim/race` has it, with see-through cars, seconds and the new order. `sim/race/tape` has version 2. | **Now.** GT3 step 4 doesn't touch these. Whoever lands second writes `RULES` anew. | Every row of the tables in section 3 has a test, also two at once. With the rules off, races are as before to the last bit. A race with rulings plays back to the same hashes, with both compilers. A tick with 12 cars takes at most 3 µs more. |
| 3. The computer's drivers | `sim/racecraft`: blue and yellow | **After GT3 step 4,** which changes the same numbers | `check_races` keeps all its limits. In 50 trials, somebody a lap ahead gets past within 1 km and loses at most 1 s. |
| 4. Alone in the game, and **first test version** | Race page, flags, notices, seconds, results, tones | **After GT3 step 4,** for `game/src/racing.rs` and the race page | A script drives through each message and each flag. The owner has driven three races with warnings, and says whether each message was right. |
| 5. Server, and **second test version** | `rules`, packets, table, log, "Practice and qualifying" | **After GT3 step 4 and step 4,** for the packets and `server.txt` | A stranger who rams becomes see-through for all. The rulings are the same in the game and on the server. An evening with friends. |
| 6. Qualifying alone | Race page, the drive, the grid | **After step 4.** It doesn't need step 5. | The times are those of the drivers in a race alone. The owner has started from a place of their own. |
| 7. Broadcasters | Tower, line, map | **After step 5** | Pictures of a race with rulings, looked at |
| 8. Review | An agent that hasn't worked on it plants bugs. `NEWS.md`, `SERVER.md`, `CONVENTIONS.md`. | After all | Every planted bug is noticed |

**To try in the first test version:** drive into somebody at the end of the straight. Brake for nothing in front of somebody. Cut every bend that you think is worth it. Turn round and drive back. Get lapped by going slowly. Was any message wrong, and was one missing that you expected?

## 5. Tests

| Check | Finds | Takes |
|---|---|---|
| Unit tests of `sim/stewards` with made-up cars: each condition just met and just missed | A condition that was turned round or forgotten | Proved with the crate, under a second to run |
| Tests of `sim/race`: each row of the special cases, seconds and order, all in made-up races without a real track | A wrong result | Under a second |
| `races judge --few` in `ci.sh`: 8 short trials, half of them traps | A judge that got careless or blind after a change of physics, a car or a number | About 6 s, beside other steps |
| `races judge` in `tools/check_races`: all trials, both cars | The same, with numbers that mean something | About a minute on 12 threads, only after a change to the judge or to the drivers |
| `game/check.sh rules`: a scripted race with `--fast` through each flag and message | A display that is wrong or missing | About 15 s, beside three others |
| `server/check.sh`: one player who rams | A ruling that doesn't arrive | Part of a run that exists, no extra time |

**Bugs to plant:** the two cars of a blow exchanged, seconds added twice or to the wrong one, see-through never ending, the reference taken from cars off the road, the level ignored on a server, a blue flag for whoever is racing for a place.

These times are estimates from the trials for this plan. Whoever builds them measures them, and they stay below the 10 s that `AGENTS.md` allows for each of `ci.sh` and `game/check.sh`.

## 6. Shared changes

| Where | What | Who else is there |
|---|---|---|
| `sim/race`, `sim/race/tape` | The judge, version 2 | Nobody |
| `sim/racecraft` | The level at the start, flags, `RULES` | GT3 step 4, and a touring car with its numbers |
| `simlab/race`, `tools/check_races` | `races judge` | GT3 step 4 gives these programs a choice of cars, which `races judge` then uses |
| `net/wire`, `net/host`, `server` | Section 3 | GT3 step 4: `car =`, and a refusal that names the car |
| `game/src/racing.rs`, `race_page.rs`, `results.rs`, `standings.rs`, `game/settings` | Section 3 | GT3 step 4. A second track adds a choice of track to the same page. |
| `game/hud`, `game/caption`, `game/audio` | Flags, seconds, tones | Nobody |
| `ci.sh`, `sim/stock.sh`, `tools/check_packages.py`, `tools/windows/build` | The new crate | GT3 step 4, single lines |
| `types`, `backend`, the car and track files | Nothing | |

**For the second track:** nothing is needed. If one can cross its infield, the rule finds that. **For the touring car:** nothing but its own trials in `races judge`.

## 7. Risks

| Risk | Response |
|---|---|
| A wrong penalty | Only clear cases, traps among the tests, and a first test version that only warns. Off is always a choice. |
| The judge misses so much that nobody notices it | Then seconds matter less than flags and see-through, which don't depend on it. Step 1 shows it before anything else is built. |
| The numbers fit the trials and not people | Step 1 uses new seeds and the owner's own races, and step 4 lets the owner judge the judge |
| Online, the one who hits sees something else than the server | 3 m/s leaves room for it, and the server alone rules. The message says what it saw. |
| Somebody uses see-through to their advantage | It gives no tow and ends only when clear of all. Driving through others gains nothing that driving past them doesn't, but step 1 counts places won while see-through. |
| Two threads change `racecraft` and the race page | Steps 3 to 5 wait for GT3 step 4 |
| Too many notices at once | One at a time, the ruling first |

## 8. Decisions

| | Question | Recommended | Instead |
|---|---|---|---|
| 1 | May the judge add seconds for contact at all? | **Yes, for clear cases,** after a test version that only warns | Messages only, and seconds only for shortcuts |
| 2 | What is the usual level? | **Warnings until you have tried it, then penalties,** alone and on servers | Warnings for good, or off |
| 3 | Does somebody become see-through after three hits? | **Yes, without asking who was to blame** | Only after three that were judged |
| 4 | Qualifying alone: part of this, or later? | **Part of it, as step 6** | Wait for race weekends, in [IDEAS.md](IDEAS.md) |
