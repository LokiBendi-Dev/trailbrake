# Race rules

Status: a plan, revised on 2026-12-27 after a review by four independent reviewers. Steps 1 to 4 are built, so races alone in the game have the rules, as messages. No server has them yet. See "What step 1 found" and the three after it in section 4. **Section 8 has what was decided overnight, for the owner to confirm. Section 9 has what is proposed after their first two races:** a ready reference lap, seconds, and "Off the track".

## Overview

Races get a judge. It shows flags, takes away the power to disturb from whoever drives dangerously, and says who drove into whom. Later it can add seconds to a result. It is a part of the race itself, so it works alone, on a server and in a recording, on any track and with any car.

1. **Protection comes first.** Whoever drives the wrong way, stands on the road or keeps driving into others becomes see-through for a while: nobody can touch them. That helps most against strangers, and a mistake in it costs nobody a place.
2. **Then messages, and only then seconds.** A wrong penalty is worse than none. So the first test versions only say what the judge sees. Seconds are a step of their own, once the owner has seen that the messages are right.
3. **The judge only speaks up in clear cases.** In trials it found 4 of 22 hard hits by a driver who looks at nobody, and blamed the wrong car in 1 of 101 hits on one that braked for nothing. Everything else is a racing incident.
4. **Shortcuts are no problem on the Falkenbruchring today.** In 545 tries to cut a bend or run wide with the roadster, none was worth more than 0.03 s. The rule is for other cars and tracks.
5. **The computer's drivers keep the same rules,** and no longer defend against somebody who laps them.
6. **Everybody can switch it off,** and a server's owner chooses for all who play there.
7. **Qualifying waits.** On a server the best lap of practice decides the grid already. Alone it belongs to race weekends, in [IDEAS.md](IDEAS.md).

## 1. Where things stand

Read in the code at 5e594a0.

| | Now |
|---|---|
| Start | The race holds all cars on the brakes until the lights go out, so nobody can start too early |
| Leaving the road | Makes the lap invalid in `sim/timing`. In a race that changes nothing. |
| Shortcuts in a race | A lap counts if the car went through the line and through each sector's start in order. A tick in which its place jumps by more than 5 m goes through none. **What it does between them isn't looked at.** On the Falkenbruchring they are 1.2 to 1.9 km apart. |
| Being put back | To the last place where all four wheels were on the road. **After a cut that is the place behind the cut.** |
| Contact | `Together::touches` gives both cars and the speed of each blow of 0.5 m/s or more, for the last tick. Nobody keeps it, apart from tests. |
| See-through cars | `Presence::Apart` exists for each car: no contact and no tow. A race uses it for all cars or none. On a server, practice uses it for cars that were put back, and the packets have a mark for each car. **Such a car looks solid** until it is within 8 m, always for broadcasters, and always in a race alone. The computer's drivers brake for it as for any other. |
| The computer's drivers | Defend one lane before a bend, also against somebody who laps them. They get round cars that stand, brake hard or come the wrong way (`races rude`). |
| Grid | Alone: back, middle or front. On a server: by the best valid lap of practice, which the countdown says. |
| End of a race | The results open 3 s after the last person is home or out, and at the latest 63 s after the first one. **A server stops the race then,** so the computer's drivers may never come home. Alone it goes on for up to 60 s behind the page. |
| Display | At the top in the middle is the mirror, or the starting lights. Notices stand below it. They go on running in a pause. |
| Recording | The race's start and what its people did. The race is driven again from that. Only races alone are recorded. |

### Measured for this plan

With stock Rust, in a copy outside the repository, with the roadster on warm tyres. A judge of about 200 lines watched races from outside, and its numbers were set by looking at the same trials. **So they are too good, and step 1 repeats them with other seeds and harder traps.**

**Leaving the road.** The computer's driver took lines that go up to 12 m beyond the road at each of the 11 bends: on the inside, on the outside, over both, and at the exit only.

| | |
|---|---|
| Tries that left the road with all four wheels | 545 |
| Best gain against the same driver on the road | 0.03 s |
| How much clean cars beat the best time of each piece of 20 m, over 300 m, after the first lap's start | 0.17 s at most, in 18,952 stretches of 52 races |
| The owner's four recorded races, 10 minutes in all | One moment off the road, after which they were put back |

Grass has 0.4 of the grip and slows the car, and walls on both sides leave no way across the infield. What wasn't tried: the GT3 car, and lines that only a person would think of.

**Contact.** Blows of 3 m/s and more.

| Trial | Who is to blame | Hits | Judged |
|---|---|---|---|
| Somebody who looks at nobody, among 11 of the computer's drivers, 24 races of 2 laps | They are, when they hit from behind | 22 | 4, all right |
| The same races, with a computer's driver behind | Mostly nobody: beside each other, or cut up at the start | 20 | 0 |
| A careful stranger, 24 races of 2 laps | Nobody | 6 | 0 |
| A car ahead brakes hard for nothing | The car ahead | 101 | **1, wrong** |
| A car ahead moves over in front of the other | The car ahead at first. Whoever hits it more than 1 s later has had some time to brake. | 27 | 9, all of the later kind |
| A car ahead is just slow | The car behind | 12 | 5, all right |
| The owner's four races | | 2 | 1: they drove into somebody at 3.4 m/s |

**What the judge misses most** are the first lap, where there is nothing to compare with yet, and places where cars brake for each other. **What it can get wrong** is a light brake test: no trial had one.

## 2. In and out

| | | Why |
|---|---|---|
| See-through cars | In, first | Work without knowing whose fault it was |
| Blue flag | In, as information | It is exact, and the computer's drivers block today |
| Yellow flag | In, as information | Warns of a car that can't be seen yet |
| "Wrong way" | In | Costs nothing |
| Contact from behind | In: a message in clear cases. Seconds later. | The one that people get angry about |
| Time gained off the road | In: a message. Seconds later. | Nothing to gain here today, but nobody knows the next track |
| Contact from the side, forcing off, weaving, blocking | **Out** | A program can't tell reliably who left too little room |
| Passing under yellow, ignoring blue | No penalty | Whether a pass had begun before is a matter of opinion |
| Giving a place back | Later | Leaving the road costs places here. Step 1 counts whether it ever gains one. |
| Qualifying alone | Later, with race weekends | It shares nothing with the judge. See the end of section 3. |
| Finished cars see-through, and the same protection in a server's practice | Later | Nobody has complained yet, and wrong way and standing cover the worst in a race |
| False starts | **Out** | The cars are held. Letting them go would only add a way to fail. |
| Driving through the pits, or stop and go | **Out** | No pit lane. Slowing down on the track as a penalty is dangerous, and hard to check. |
| Damage | **Out** | A blow costs time already. With damage, the one who was hit would pay for what no judge can decide. |
| Pit stops | **Out** | No pit lane, no fuel, and tyres last for a race of this length |
| Safety car, disqualification, points | **Out** | For leagues and championships |
| Race control by a person | A plan of its own | As [BROADCASTING.md](BROADCASTING.md) says |

## 3. Design

### The judge

A new crate `sim/stewards`, below `sim/race`. It knows only `math` and `types`, and gets for each tick what it needs of each car: progress, place on the track, speed along it, how much it slides, whether it is off the road or against a wall, whether anybody is steering it, and the blows between cars. It gives back flags, who is see-through, and rulings.

- **Why a crate:** `sim/race` has about 970 lines, near the limit. And a judge without cars can be tested with made-up ones.
- **Why inside the race:** the race alone decides about a race. So the judge's state is in `Field` and in its hash, and a recording plays the rulings again by itself.
- **With the rules off it isn't there:** it does nothing and isn't in the hash. So such a race is as today to the last bit, and `races hashes` proves it.
- **It never asks for a practised line,** so it works on a server without the computer's drivers. It never counts on walls, on a number of sectors or on a length of 3.96 m: a car's length comes from its body.
- **It has fixed room:** 16 cars, 4 s of the past of each, 16 open blows, and the last 32 rulings. A tick allocates nothing.
- **It is switched on like `without_contact`,** with `Race::with_rules` and `Contest::with_rules`. So no call that exists today changes.
- **The physics doesn't change.** `PHYSICS`, best laps and the time trial stay as they are.

### See-through cars

A see-through car can't touch anybody, gives no tow and gets none.

| Reason | Begins | Ends |
|---|---|---|
| Wrong way | After 2 s, faster than 3 m/s | When it drives the right way |
| In the way: slower than 0.35 of what others drive there, or than 5 m/s where nobody has driven yet | After 5 s, counted from the lights going out at the earliest | When it has been quicker than that for 1 s, so that nobody can creep on for good |
| Nobody steers it, since the player's connection stalls | At once, on servers only | With the first input |
| Drove into others: the second hit that was judged | At once | After 30 s, and after 60 s for each further one. Losing the tow is small, and driving through others would be a reward, so it doesn't last. |

| State | Becomes |
|---|---|
| Solid | See-through, when a reason begins |
| See-through, with one or several reasons | Clearing, when the last one has ended |
| Clearing: no reason, but others may be near | Solid, once there is room by the rule for cars that are put back: nobody within 8 m, and nobody arrives within 4 s. After 5 s of waiting, 8 m are enough. See-through again, with a new reason. |

- **Being put back** ends "wrong way" and "in the way", since the car then stands in a free place. A time for driving into others goes on.
- **Off the road, away or out:** nobody sees the car anyway. Times and counts go on.
- **When a server's race is over,** practice begins with all cars solid, by its own rule.
- **One can see it:** the car is drawn half clear at any distance, and clearer when near. That is new for races alone, for broadcasters, and beyond 8 m.
- **The computer's drivers don't see it,** and drive through it like everybody.

**Could somebody use it?** Standing for 5 s costs more than driving through a queue gains. Two judged hits cost time too. But 30 s without contact in a tight bend may win places. **A stalled connection can be used,** as step 2 measured, and step 5 has to do something about it.

### Flags

| Flag | Shown to | From | Until |
|---|---|---|---|
| Blue | Whoever is about to be lapped | A solid car that still races, and is at least half a lap further, is less than 1.5 s behind on the road | It is past, more than 2.5 s behind, or no longer one of these |
| Yellow | All who are less than 300 m before the place, along the track | A car there is in the way or drives the wrong way for 0.5 s, 20 s after the start or later, and 5 s after it was put back, since it has to get going | It has driven normally for 1 s, is see-through, was put back or is out |

- **Yellow ends once the car can't be hit,** so nobody can hold it up for more than about 5 s at a time.
- **If both would show,** it is yellow.
- **Neither has a penalty.** In 52 races a car was in the way 10 times.

### Contact from behind

Judged in the tick of the blow. **All of these must hold,** or it is a racing incident:

| | Condition | It keeps out |
|---|---|---|
| 1 | The blow was at 3 m/s or more, and at least what the car's hardest braking makes in 0.25 s: 3 m/s for the roadster, 4.9 for the GT3 and the touring car | Leaning on each other. Online the other car is shown carried on by up to 235 ms, and braking alone makes that error. |
| 2 | Middles more than 0.7 of a car's length apart along the track, and less than 1.5 m across it | Side by side, corner to corner |
| 3 | They weren't beside each other in the last 2 s | Two who fight for a bend |
| 4 | The car ahead didn't come more than 0.7 m towards the other's lane in the last 2 s, from more than 0.85 of its width beside it. From nearer, it was in front already, and all move that much along a line through a bend. | Moving over in front of somebody |
| 5 | The car ahead was on the road for 3 s, touched no wall, doesn't slide, wasn't just put back, and is faster than 5 m/s | Spins, coming back onto the road, obstacles |
| 6 | It was no slower than 0.8 of what is usual there, and in the last 4 s it lost no more than 2% of its own speed there a lap earlier. That speed counts as at least 0.95 of what is usual, or else the same trick in each lap would pass for a habit. | Braking for nothing, also lightly |
| 7 | Neither was hit by a third car in the last 1.5 s | Being pushed into somebody |
| 8 | Both were racing before that tick, somebody steered both, and the lights went out 8 s ago or more | The start, the lap after the finish, a stalled connection |
| 9 | Neither was shown a yellow flag in the last 3 s | Braking for a crash ahead |

**Usual** is the middle one of what at least two other cars did there, each by its last time. With fewer, nobody is judged: a car that brakes for nothing at the same place in each lap would look usual. So nobody is judged in the first lap, and never in a race of two.

**One blow:** touches of the same two cars belong together until they haven't touched for 1 s. The hardest one so far counts, with how the cars were at that moment. So a light tap doesn't hide the hard hit after it, also if the tap was judged as harmless already.

### Time gained off the road

This is how it is built. Section 9 proposes a ready reference lap instead.

| | |
|---|---|
| Begins | When the car touches the ground and no wheel is over asphalt or kerb, as `sim/timing` says it |
| Ends | 100 m after a wheel is back on the road and has stayed there |
| Compared with | The better one of the car's own clean time for that stretch in an earlier lap, and the sum of the least clean times of all cars for each piece of 20 m. **Without a clean lap of its own, nothing is judged,** since a quick driver is quicker than slow opponents everywhere. |
| Clean | Not off the road in the 3 s before or after, and not in the first 1,000 m after the start |
| Gained | If it was faster than that by more than 0.3 s |
| A jump | A stretch in less time than at 100 m/s is always a gain, also in the first lap. That is a cut across an infield. |
| Not judged | If the car was hit in the 2 s before it left the road, or was shown a yellow flag in the 3 s before. What happens later doesn't make it quicker. A jump always counts. |

| State | Becomes |
|---|---|
| On the road | Off |
| Off | Back, with a wheel on the road. Judged by the time so far, if it crosses the line at the end. Dropped, if it is put back or out: it goes back to where it left. |
| Back | Off again, as one stretch, within the 100 m. Judged after them, at the end of the race, **or when it is put back,** since it keeps its new place then. |

### Messages, and seconds later

**Until step 6 a ruling is a message** and changes nothing about the result. It says only what is certain: "You hit Anna from behind", "You gained 0.4 s off the road".

**Step 6 adds seconds,** if the owner wants them. Section 9 proposes which come first:

| For | Seconds |
|---|---|
| Contact from behind that made the other car spin, leave the road or lose a place to a third car within 3 s. Not if it was put back by its own wish, or left. | 5 |
| Time gained off the road | Twice the gain, rounded up to whole seconds, but at most 5 s more than the gain. So 0.4 s cost 1 s, and a jump that saves 30 s costs 35. |

- **Time stays time.** `Finish::ticks` is the time on the road, and the seconds stand beside it. Finished cars go by laps, then by both together, then as today. So nobody falls behind a car that they lapped.
- **All who show results use the same sum:** both pages of results, the captions, the order that the game works out itself online, and the server's log. Today each of them takes the difference of the times.
- **The results wait until they are certain:** 3 s after the last person is home as today, but also until every open blow is judged, and until the race's time has passed the sum of every finisher with seconds. Then nobody on the way can still beat them. The end after 60 s stays, and so does the server's own limit.
- **At a forced end,** open blows are dropped, and the order stands as it is.
- **Whoever leaves after the finish** is still judged for what was open.
- **During the race** the order is that on the road, with "+5 s" beside the name.

### Special cases

| What happens | What the judge does |
|---|---|
| Rules are off | Nothing |
| Contact is off on a server | No blows, and see-through changes nothing. Flags and "wrong way" work. |
| Cars hit each other in a pile | Each pair is judged alone, and condition 7 drops most of them |
| A blow in the tick of the finish | Counts, since both were racing before it |
| The connection stalls | After 250 ms nobody steers the car, and the server says so with `race::Wish::Unsteered`. It becomes see-through at once, and its blows aren't judged against anybody. After 5 s it is off the road, as today. |
| A car faults | As for being put back |
| The computer drives a person's car after the finish | Isn't judged |
| Two rulings in one tick | By the number of the car that they are about, contact first |

**In a tick:** orders, who is see-through, the cars' step, faults, progress and finishes, the judge, putting back, phase, order. The judge remembers who was racing before the step. So a car becomes see-through in the tick after the judge says so, except one that nobody steers: that is at once.

### The computer's drivers

- **They are judged like people.** In 48 races none of the 23 hard hits with one of them behind was judged against them.
- **Blue flag:** from 3 s before the other car is there, they don't defend, leave the line, and lift until they are at 0.6 of its speed or of their own plan, also under yellow. Further back than 1.5 s, they lift only for somebody quicker than their own plan is there. If somebody follows within 20 m, they lift only once the other car is beside them, since lifting before would bring that one into their tail. They pass back only somebody who is clearly slower.
- **See-through cars** don't exist for them. They drive through.
- **Yellow flag:** nothing new. They get round such cars already.
- **A message or seconds** change nothing about how they drive.

### Strictness

| Level | Flags | See-through | Messages | Seconds |
|---|---|---|---|---|
| `off` | | | | |
| `warnings` | Yes | Yes | Yes | |
| `penalties`, from step 6 on | Yes | Yes | Yes | Yes |

- **Alone** it is the row "Rules" on the race page. **On a server** it is `rules = warnings` in `server.txt`, for all, and the table shows it.
- **The numbers can't be set.** They are tested as they are.

### Strangers on a server

Anybody can join, and there are no accounts. Seconds don't impress somebody who came to disturb, so see-through does the work. **What it doesn't stop:** side blows and blocking on purpose. Throwing people out needs somebody with that right, and belongs to race control.

### What the driver sees and hears

| | |
|---|---|
| Flag | In the place of notices, below the mirror: a bar in the flag's colour, and always a word. "Blue: let them past", "Yellow: car in 200 m". It stays as long as the flag. |
| Wrong way | "Wrong way" in the same place, before any other |
| A ruling | A notice for 5 s, to both cars |
| Being see-through | A line under one's place: "Others can't touch you" |
| Sound | One short tone for a new flag or ruling, made like the other sounds, with the overall volume. No voice. |

- **One at a time:** wrong way, yellow, blue, ruling, then all other notices. A ruling waits up to 5 s for its turn.
- **In a pause** notices have to wait, which they don't do today.

### Server and packets

| Where | What |
|---|---|
| News, 31 times a second | One byte: the player's flag, and whether it is the wrong way. How far to a yellow is in steps of 10 m in a second one. The see-through mark is there already, and the host takes it from the race in each tick. |
| Board | The level, and the last 4 rulings: a number that grows, the kind, and the names of both cars, about 150 bytes. **Names and not places,** since somebody new can get the place of whoever has left. They begin afresh with each race. |
| Who joins or comes back | Gets no notices of rulings that are older |
| `server.txt` | `rules`, written out in the file that we ship. A missing line means the usual value. **An older server refuses a file with this line,** so `SERVER.md` says to take it out before going back a version. |
| The server's log | A line for each ruling |

The longest news in its test has 1,124 of 1,200 bytes, and the longest board 3,012 of 4,000. Both were printed from the tests for this plan.

### Broadcasters

They see flags on nobody, and see-through cars as half clear. The line "Ben hit Anna from behind" and "+5 s" in the tower come with or after step 6, only with the owner's word, since broadcasting is paused.

### Recordings and settings

- **Race recording:** version 2 has the level. The rulings come out of the race again. It needs no mark for a stalled connection, since only races alone are recorded.
- **`racecraft::JUDGE`** is the digest of two reference races with the rules on, both in `simlab/race/src/rules.rs`. `judged` has flags, see-through cars and a ruling. In `lapped`, a driver of the computer makes way for a leader and a person's connection stalls. Otherwise a change of any of these wouldn't show. It is apart from `RULES`, so only recordings with the rules on are lost when the judge changes, and older ones can still be played.
- **The owner's four races:** step 1 wrote down what the judge saw in them, into a file beside the recordings on the owner's PC. It never comes into the repository.
- **Settings:** `rules` in "Race".

### Later: qualifying alone

Kept here so that it needn't be thought out again: a fourth choice for the place at the start. One drives alone for two laps that count, as in the time trial. The opponents' times come from their plans of a lap, which takes 0.3 ms each, instead of 22 laps that are really driven. No valid lap means the last place.

## 4. Steps

One branch for each step. **Each can land alone:** until step 4 all races of the game run with the rules off, and all reference numbers stay.

"GT3 step 4" is the step of [GT3.md](GT3.md) that brings races and the server to the second car. It is being built on branch `gt3-car-4`.

| Step | Work | Can start | Done when |
|---|---|---|---|
| 1. The judge | `sim/stewards`, and `races judge` in `simlab/race`, which watches races from outside and lists the rulings, also of a recorded race | **Now,** with the roadster. The GT3 car's trials come once GT3 step 4 has its line and the choice of a car in `simlab/race`. | The numbers below are met. The owner gets the list for their own races. |
| 2. The race with rules | `sim/race`: flags, see-through, rulings, the mark for a car that nobody steers. No seconds, and the order stays. | **Now, after step 1.** GT3 step 4 doesn't touch `sim/race`. The second track's change to the grid there should land first. | Each row of the tables of see-through, flags and special cases has a test, also two at once. With the rules off, `races hashes` gives what it gives today. With them on, both compilers give the same. A tick with 12 cars takes at most 3 µs more. |
| 3. The computer's drivers | `sim/racecraft`: blue flag, and see-through cars | **After GT3 step 4,** which changes the same numbers | `check_races` keeps its limits with the rules on. In 54 trials with each car, somebody a lap ahead gets past within 1 km. Half of them lose at most 1 s, and 90% at most 2 s. **This goal was chosen after the numbers had been seen.** The first one, that nobody loses more than 1 s, was missed. |
| 4. Alone in the game, and **first test version** | Race page, flags, notices, tone, drawing, recording version 2, `JUDGE`. Built: see "What step 4 found". | **After GT3 step 4 and steps 2 and 3,** for `game/src/racing.rs`, the race page and `simlab/race` | A script brings up a flag and a ruling, looked at in pictures. A race with rulings plays back to the same hashes. The owner has driven three races and says whether each message was right. |
| 5. Server, and **second test version** | `rules`, packets, table, log, and something against faked stalls (see "What step 2 found") | **After GT3 step 4 and step 4,** for the packets and `server.txt` | On the made-up net, a player who turns round is see-through for all, and both players get the same ruling, also with lost packets. An evening with friends. |
| 6. Seconds | Section 3, with all who show results | **Only after the owner's word,** once both test versions were right | Each case of the results has a test: overtaken by the clock, lapped, tied, left after the finish, forced end. Then the judge's list of the evening is right in every case. |
| 7. Broadcasters | A line and the tower | After step 6, only with the owner's word | Pictures, looked at |

**Each step plants the bugs of its own checks.** After step 5 an agent that hasn't worked on it reviews all, and `NEWS.md`, `SERVER.md` and `CONVENTIONS.md` are brought up to date.

**What step 1 has to reach,** with seeds that nobody has looked at while setting the numbers:

| | |
|---|---|
| Wrong rulings in 300 hits on a car that brakes for nothing: hard, by a dab of 0.3 to 0.6 s, by lifting in front of a tow, and 40 m too early | None. That still allows 1 in 100. |
| Rulings against the computer's drivers in 50 races | None that a look at the numbers can't explain |
| Hard hits by a driver who looks at nobody that are found, after the first lap | A third or more, so that a judge who says nothing fails too |
| A clean driver who is 5 to 10% quicker than the field, warm and cold tyres | No gain off the road |
| A planted jump across an infield, on a made-up track without walls | Found each time |
| Honest followers over a made-up line with 150 ms, by `simlab/net` | No ruling |

**If contact doesn't reach that,** its messages stay out as well, and flags and see-through go on without the fourth reason. The owner is told.

### What step 1 found

**The judge finds far too few hits, so contact messages and the fourth reason stay out.** It keeps its other goals as far as the trials could show. The code still lists contacts, but rules on them only if asked to, with `Stewards::with_hits`. `races judge` goes on saying that this goal fails.

"Loose" limits allow a loss of 4% against the car's own last lap, whatever that was. "Careful" ones are those of the table in section 3, and are in the code. Both were set by the same trials. The last two columns are the careful ones with seeds that nobody had looked at.

| | Goal | Loose | Careful | New seeds | New seeds, GT3 car |
|---|---|---|---|---|---|
| Wrong, of the hits on a car that brakes hard for nothing | 0 | 1 of 139 | 0 of 131 | 0 of 143 | 0 of 51 |
| Wrong, after a dab | 0 | 0 of 63 | 0 of 60 | 0 of 62 | 0 of 44 |
| Wrong, after a lift | 0 | 6 of 52 | 0 of 48 | 0 of 62 | 0 of 96 |
| Wrong, after braking 40 m too early | 0 | 10 of 60 | 0 of 52 | 0 of 71 | 0 of 50 |
| **Wrong in all** | **0 of 300** | **17 of 314** | **0 of 291** | **0 of 338** | **0 of 241** |
| **Found, of the hits by a driver who looks at nobody** | **A third** | **31 of 72** | **3 of 72** | **4 of 72** | |
| Found, of the hits on a car that is just slow | | 20 of 32 | 3 of 32 | 4 of 32 | 0 of 21 |
| Against the computer's drivers | 0 | 0 of 11 | 0 of 11 | 0 of 13 | |
| Gains where there was nothing to gain, in drives that ran wide | 0 | 0 | 0 of 14 | 0 of 14 | |
| Cuts across an infield that were found | All | 18 of 18 | | 18 of 18 | |

- **It isn't free of mistakes.** With an earlier set of new seeds, 1 of 322 was wrong, after a lift. And of 142 hits on a reckless driver around when it lifted to let others by, 4 were judged. Those aren't in the table, since nobody is clearly to blame there.
- **Why not both:** a car that is hit from behind has mostly lost 2 to 5% of its speed anyway, by driving another line or behind somebody. A lift in front of somebody looks the same. Limits in between do no better: by the recorded hits, 3% found 17 of 72 with 1 wrong.
- **Not shown:** the slow connection and the careful driver. In 12 and 25 races they never hit anybody in the back, so there was nothing to judge. The computer's drivers hit somebody only 13 times in 50 races.
- **The drives that ran wide lost 0.9 s or more,** so they would only show a judge that is wrong by over a second. Leaving the road costs that much here.
- **What could help later:** what the drivers did with their pedals, which the race knows, instead of how their cars moved. Then a lift and a slower line aren't the same any more. Nobody has tried it.
- **The owner's five recorded races** have one clear case: they hit a car from behind at 3.4 m/s.

### What step 2 found

**The race has its judge, behind `Race::with_rules` and `Contest::with_rules`, and nothing switches it on yet.**

| Goal | Found |
|---|---|
| With the rules off, all as before | `races hashes` gives the same 405 lines as before step 2, and `RULES` is the same |
| With them on, both compilers give the same | `races rules check`, by both compilers, since step 4: one race with see-through cars, both flags and a ruling, and one in which somebody is lapped and somebody stalls |
| At most 3 µs more for a tick with 12 cars | **1.4 µs more on average,** by `races ticks` on a quiet PC: 66.1 µs instead of 64.7. The slowest ticks take as long as before: 237 µs with the rules and 239 without. |
| A test for each row of the tables, also two at once | The judge's own tests have the rows, and those of `sim/race` show that the race does it. **Without a test in the race:** "drove into others" and a pile of cars, since races don't rule on contact, and who really drives a car after its finish. |
| Places won by see-through cars | See below |

**Whoever fakes a stalled connection wins places.** `races stalls` drives 12 races of two laps against 11 of the computer's drivers, with seeds from 700 on. The stranger of `races limits` drives in them, and only uses the rules differently:

| | See-through for | Places won while see-through | Finished on average |
|---|---|---|---|
| Drives as usual, with the rules or without them | 0 s | 0 | 6.1 |
| Stops on the road for 5.2 s once | 1.8 s | 0, and 0.6 lost | 10.9 |
| Lets the connection stall for 0.3 s behind others, 4.2 times in a race, and drives through them | 11.8 s | 3.6 | **3.3** |

Each stall of 0.3 s is worth about 3 s without contact, since the car only gets solid again once there is room. Nothing alone in the game can stall, so it matters from step 5 on. A stall of an honest player must stay harmless for others, so the way out isn't to leave the car solid. **Proposed for step 5:** from the third stall of a race on, the car is off the road at once and then put back, as today after 5 s. That costs more than it wins. Nobody has tried it yet.

- **Recordings stay as they are.** They have no mark for a race with rules, and a stall isn't written down. A race with rules can be recorded, but doesn't play back. Nothing does that today, and step 4 adds the mark for the rules. A stall needs none, since only races alone are recorded.
- **Planted mistakes:** 11 of 12 in the race were noticed by its tests. The twelfth was that a car at a wall isn't reported to the judge, which only counts for who drove into whom.

### What step 3 found

**With the rules on, the computer's drivers let a leader past quickly. The first goal, that no leader loses more than 1 s, was missed:** 40 of 108 do. The goal is now that the leader loses at most 1 s at half of the cars that it laps, and at most 2 s at 90% of them. **It was chosen after the numbers had been seen,** so meeting it proves nothing today: it only says from where on a later change is worse. And it is the third one: "nobody over 2.5 s" stood here in between, and these seeds broke that too. The owner has accepted the step with these numbers. `races lapping` has a leader with all the grip against six of the slowest, 54 times somebody a lap down for each car, all of which could be compared with free laps. The seeds, from 1700 on, set nothing in the drivers:

| | Goal | Roadster, rules off | Rules on | GT3 car, rules off | Rules on |
|---|---|---|---|---|---|
| Past after, by half | | 769 m | 120 m | 798 m | 143 m |
| Past after, at most | 1,000 m | 1,781 m | **339 m** | 2,090 m | **270 m** |
| Took more than 1,000 m | 0 | 17 of 54 | **0** | 19 of 54 | **0** |
| The leader lost, by half | 1 s | 1.96 s | 0.73 s | 2.13 s | 0.89 s |
| Lost, in 90% | 2 s | 3.49 s | 1.76 s | 2.90 s | 1.59 s |
| Lost, at most | First 1 s | 6.04 s | **4.19 s, missed** | 4.08 s | **2.96 s, missed** |
| Lost more than 1 s | First 0 | 52 of 54 | **19, missed** | 54 of 54 | **21, missed** |

"Past after" counts from where the leader is 1.5 s behind. By then the slow car has begun to make way, so a part of the gain is that it starts earlier. The loss counts from 4 s behind until 300 m after the pass. With the rules on, nobody touched and nobody was passed back.

- **They make way before the flag.** A slow car leaves the line once the leader is less than 3 s behind, and lifts until it is at 0.6 of the leader's speed or of its own plan. Between 3 and 1.5 s it lifts only for somebody quicker than its own plan is at their place. The flag comes out 1.5 s before, which is too late to get off the line.
- **The plan was wrong here.** It said to keep the lane, and to lift only for a car beside. In the first short trials that cost the leader more than no rule at all. Lifting from the flag on, still on the line, came next and was about half as good as now. The numbers come from about 35 variants, tried with seeds 40 to 43 and from 500 on. The last ones hardly differed, so more of the same won't help.
- **Three sets of seeds were spent on judging.** Those from 900 on judged the first form. Those from 1300 on judged one whose loss was only counted from 1.5 s, which hid about 0.3 s. Those from 1500 on found two leaders held up for more than 1,000 m, by a mistake that is mended.
- **What is left** is lost mostly in slow bends, where there is hardly room to pass before the next straight: from 4,000 m to the line, and from 500 to 1,000 m. The worst of all, 4.19 s, was at 440 m.
- **A slow car may cross the track in front of the leader,** where the line changes sides. Keeping its lane for the last second didn't help in trials, so that isn't in it.
- **A leader who stays behind on purpose,** as a person could, holds the slow car near 0.6 of its plan for as long as they are within 1.5 s. Up to 3 s it stays off the line and doesn't defend.
- **Whoever lifts has to say so.** The computer's drivers know what the others are up to. As long as the slow one said that it goes on at full speed, the leader stayed behind it, and once both slowed down to 8 m/s.
- **They drive through a see-through car only while it has a reason.** Once that is over it may be solid again in any tick, so they look out for it. Before, it could turn solid 8 m ahead of somebody who hadn't seen it. **For people that is still so:** a car that has waited for 5 s only needs 8 m of room.
- **If two are lapped together,** each counts for an equal share of what they cost. So the numbers are about cars that were lapped, and a leader who loses 4.5 s behind three at once is three times 1.5 s.
- **`races lapping` has no limit for the worst case,** and runs only by hand, so it wouldn't notice every change for the worse.
- **Not shown:** a person as the leader. The leader here is a driver of the computer, who knows what the slow one is up to. Nor is it measured what making way costs the slow car.
- **`check_races` gives the same numbers with the rules on,** for both cars and all its seeds: `starts 100`, `chase 50`, `limits 50 5` from seeds 101, 201 and 501, and `limits 1 20 301`. So no limit is worse. The roadster's 1.70 s off the road, where 1 s is allowed, is broken with them on as with them off. **But this shows only that the rules do no harm:** nobody is lapped or see-through in these races. How drivers behave then is shown by `races lapping` and the tests.
- **With the rules off** nothing changes: the same 405 lines from `races hashes`, and the same `RULES`.
- **`check_races --rules` leaves `rude` out,** since the others drive through most of its cars then, so it couldn't fail.
- **Two tests ask for less than in the first form of this step,** since the drivers do something else now. A car about to be lapped may leave its lane again, also to pass somebody, and it lifts in 3/4 of the ticks under a blue flag instead of 9/10, since it stops at 0.6. After a review, two tests ask for the reasons: whenever it doesn't lift it has to be that slow already, and it never moves over into somebody beside it or ahead.
- **Planted mistakes:** all 17 were noticed by the tests of `sim/racecraft`.

### What step 4 found

**The rules are in the game for races alone, as messages only.** "Rules" on the race page has "Warnings", the usual choice, and "Off". Nothing changes with "Off", and the opponents drive as before.

- **What one sees:** a band in the flag's colour with a word below the mirror, a ruling as a notice for 5 s, and "Others can't touch you" below one's place. Of these there are pictures from a real race, but none of a yellow flag, and none of somebody else's see-through car: no script brings them up. For these there are only unit tests.
- **What one hears:** one tone for a new flag and for a ruling. Nobody has listened to it yet. The tests only say that it is there, ends, and is never too loud.
- **A see-through car is half clear,** and down to 0.2 within 6 m of the player's own car, which hides nothing then.
- **Older recordings still play.** The plan said that they couldn't. The judge has a number of its own now, `racecraft::JUDGE`, and `RULES` stays what it was. A recording from before says nothing of a judge, and is read as one with the rules off.
- **"Wrong way" stays while one stands still.** It ends only when the car drives the right way, as planned. So whoever goes backwards a little and then stops is told so until they drive on, and sees no blue flag meanwhile. Other notices wait too, but not the one that says how to get up from the roof.
- **The blue flag comes once for each leader,** and rings each time, if they are more than about 1.5 s apart. If a higher flag comes in between, it comes and rings again after that.
- **Some flags last 0.1 s,** such as "Wrong way" while one cuts across. A flag stays for at least 1 s now, so that one can read it, unless one that comes before it takes its place.
- **A cut has to be large to count in the first lap.** None is known on the Falkenbruchring, so there a message about time gained needs a clean lap first, and the first 1,000 m after the start aren't clean. In a race of 3 laps, only cuts in the second and third one can bring a message.
- **`simlab/race/narrow.track`** is new, for the checks alone: two long straights 30 m apart. One of the two reference races for `JUDGE`, and `game/check.sh rules`, drive on it, since on the real track nobody is lapped within a minute. In the other one, on the oval, a very slow driver of the computer is lapped. Without it, a change of how they make way went unnoticed.

**To try in the first test version,** three races with "Warnings": turn round and drive back. Stop on the road. Get lapped by going slowly. In the second lap, cut every bend that you think is worth it. Is the tone right? Was any message wrong, and was one missing? Nothing is said when you drive into somebody, as decided.

## 5. Tests

| Check | Finds | Takes |
|---|---|---|
| Unit tests of `sim/stewards` with made-up cars: each condition just met and just missed | A condition that was turned round or forgotten | Under a second, besides the proof |
| Tests of `sim/race`: what the race does with reasons, flags, rulings and special cases | What the judge isn't told, or the race doesn't do. See "What step 2 found" for the rows without one. | About a second |
| `races lapping`, by hand and in `tools/check_races --rules`: 54 passes of slow opponents. | Opponents who hold up whoever laps them | About a minute on a quiet PC |
| `races rules check`, in `ci.sh` with both compilers: two races with the rules on as well, against `racecraft::JUDGE` | A race with rules that isn't the same everywhere, and a change of the judge that nobody wanted | 31 to 43 s beside other steps on a busy PC. The two races with the rules on are 11 s of its 75 s of work. The comparison that `same-rules` made before is gone. |
| `races judge --few` in `ci.sh`: 8 short trials, half of them traps. It asks for all goals but the third of the hits, for which it is too small. | A judge that got blind or careless after a change of physics, a car or a number | 9 s on a busy PC, and 70 s of work, beside other steps |
| `races judge`, by hand: all 220 trials, with any car: `races car gt3 judge`. **It fails, by the goal that contact misses.** So it isn't in `tools/check_races` yet, which would then fail for the opponents too. | The same, with numbers that mean something | Some minutes, only after a change to the judge or the drivers |
| A test in `net/host` with real guests on the made-up net | A ruling or a flag that doesn't arrive | Under a second. `server/check.sh` can't do it: it plays for 20 s, and the first ruling can come after 24. |
| `game/check.sh rules`, with `--fast`: goes backwards, is lapped, cuts across, and plays the recording back | A flag or a ruling that doesn't reach the driver, and a recording that leaves the rules out | 27 s, beside three other parts. So about 7 s more in all. |

**Bugs to plant:** the two cars of a blow exchanged, a reason that never ends, "in the way" counted from the lights coming on, the reference taken from cars off the road, a level that is ignored on a server, a blue flag for whoever fights for a place, a ruling shown again with each board.

These times are estimates from the trials for this plan. Whoever builds a check measures it. If `ci.sh` or `game/check.sh` gets more than about 10 s longer, room is made or the owner is asked.

## 6. Shared changes

| Where | What | Who else is there |
|---|---|---|
| `sim/race` | The judge | Step 3 of the second track, which lets a track's file say on which side the first car starts. It changes `begin`, and should land before step 2 here. |
| `simlab/race` | `races judge`, in a file of its own | GT3 step 4: the choice of a car. One line in `main.rs`. |
| `sim/racecraft`, `sim/race/tape` | Steps 3 and 4 | GT3 step 4, and a touring car with its numbers |
| `net/wire`, `net/host`, `net/guest`, `server` | Step 5 | GT3 step 4: `car =`, and a refusal that names the car |
| `game/src/racing.rs`, `race_page.rs`, `game/settings`, `game/session` | Step 4 | GT3 step 4. A second track adds a choice of track to the same page. |
| `game/hud`, `game/audio` | Flags, tone | Nobody |
| `ci.sh`, `sim/stock.sh`, `tools/check_packages.py` | The new crate. Its rule stands above the one for all of `sim/`. | GT3 step 4, single lines |
| `types`, `backend`, car and track files | Nothing | |

**For the second track** ([TRACK-2.md](TRACK-2.md), on branch `night`): its step 3 comes first in `sim/race`, and its new packets and step 5 here come one after the other. The judge needs nothing of it. If one can cross its infield, the rule finds that. It has steep descents, where all brake earlier, and the judge compares with what others do at the same place. `races judge` runs on it as soon as it has a practised line.

**For the touring car** ([TOURING-CAR.md](TOURING-CAR.md), on the same branch): nothing but its own trials in `races judge`.

## 7. Risks

| Risk | Response |
|---|---|
| A wrong ruling | It is only a message until the owner says otherwise, and it can be switched off |
| The judge misses so much that nobody notices it | Flags and see-through don't depend on it. Step 1 shows it before anything else is built. |
| The numbers fit the trials and not people | New seeds, light brake tests and the owner's own races in step 1. Then the owner judges the judge. |
| Somebody uses see-through to their advantage | It is short, and ends only with room around. Step 2 counts places won with it. |
| A car turns solid in front of somebody | The rule for cars that are put back, which looks 4 s ahead |
| Online, the one who hits sees something else than the server | Condition 1 leaves room for it, and step 1 tries it with 150 ms |
| Two threads change the same files | Steps 3 to 5 wait for GT3 step 4 |
| Too many notices | One at a time, with a fixed order |

## 8. Decided overnight, for the owner to confirm

On 2026-12-27 the owner was asleep and had asked for the recommended choice to be taken. None of these is hard to turn round before step 4.

| | Decided | Instead |
|---|---|---|
| 1 | **Messages first.** Seconds are step 6, and need your word after both test versions. | Seconds from the first test version on |
| 2 | **"Warnings" is the usual level,** alone and on servers | Off, until somebody switches it on |
| 3 | **After the second judged hit a car is see-through for 30 s,** then for 60 s each time | For the rest of the race, or never for hits |
| 4 | **Blue and yellow flags only inform** | Seconds for whoever holds up a leader |
| 5 | **Qualifying alone waits** for race weekends | A step of its own after step 4 |
| 6 | **Broadcasters' graphics wait** for step 6 and your word | Right after the server |
| 7 | **Out for good reasons, not for now:** false starts, damage, pit stops, a safety car | Name the one that you miss |

While step 1 was built, these came up:

| | Decided | Instead |
|---|---|---|
| 8 | **No message "you hit somebody", and nobody becomes see-through for it,** since contact misses its goals | The loose limits, which find 4 in 10 and blame the wrong car in 1 of 20 traps. Or another try with the drivers' pedals. |
| 9 | **The careful limits stay in the code,** so that `races judged` can list clear cases of an evening | The loose ones |
| 10 | **A known failure keeps the full `races judge` out of `tools/check_races`** | Lower goals, which would hide what is open |
| 11 | **Flags and see-through are in the crate already,** with tests, but no race uses them. Its hash comes with step 2, which needs it first. | |
| 12 | **The slow connection is made up in `races judge`,** by a follower who sees others 235 ms late, and not with `simlab/net` | The made-up net, in step 5 |
| 13 | **A race of two has no judge for contact,** since nothing tells a trick from a habit there | The lap before, which lets the same trick through in each lap |

While step 2 was built, these came up:

| | Decided | Instead |
|---|---|---|
| 14 | **"Nobody steers it" is a wish, `Wish::Unsteered`,** beside being put back and leaving. So only the recording's format had to name it, which leaves it out. | A field of its own in `Order`. Then a car could be stalled and be put back in one tick, which no server needs. |
| 15 | **The hash of a race has the judge only with the rules on.** So old recordings and `RULES` stay. | |
| 16 | **Races don't tell the judge how hard a car brakes,** since only who drove into whom goes by it | |
| 17 | **Faked stalls are left for step 5,** and written down in "What step 2 found" | A limit now, before any server uses the rules |

While step 3 was built, these came up:

| | Decided | Instead |
|---|---|---|
| 18 | **Accepted by you on 2026-12-27.** **The computer's drivers lift and leave the line 3 s before a leader is there,** so before the blue flag, and not only for a car beside them | As planned, which holds the leader up more than today |
| 19 | **The goal for the lost time was lowered to what was found:** at most 1 s at half of the lapped cars, and at most 2 s at 90%. It replaces "nobody over 2.5 s", which stood here for a while and was missed as well. 40 of 108 lose more than 1 s, where it is 106 with the rules off. You accepted the numbers, but not this wording of the goal, nor that it has no limit for the worst one, which was 4.19 s. | The first goal, which `races lapping` would go on failing. Or a limit for the worst one too. You ruled out driving through cars under a blue flag. |
| 20 | **`tools/check_races --rules` isn't in `ci.sh`,** since it takes many minutes, and fails by the 1.70 s that the roadster is off the road, with the rules on as with them off | |
| 21 | **After 5 s of waiting, 8 m of room are enough for a car to be solid again,** as before. The computer's drivers look out for it now. A person sees it only by how it is drawn, in step 4. | To wait for as long as it takes. Then somebody could stay see-through in a crowd. |

While step 4 was built, these came up:

| | Decided | Instead |
|---|---|---|
| 22 | **The judge has its own number, `JUDGE`,** so older recordings can still be played, also those of the format before | One number for both, as planned. Then every older race is lost now, and with each change of the judge. |
| 23 | **"Wrong way" stays until one drives the right way,** as planned, also while one stands, and hides a blue flag and other notices then, but not on the roof | It goes after some seconds of standing |
| 24 | **A flag shows for at least 1 s,** also if its reason is over before. "Wrong way" comes before yellow, and yellow before blue, and these take the place of a lesser one at once. A lesser one that comes and goes while a higher one shows isn't shown at all. | As short as it is, which can be 0.1 s |
| 25 | **A flag comes before a ruling, and that before all other notices.** A ruling waits for up to 5 s for its turn, and is dropped after that. What the driver has just switched is dropped as well. | Both at once, one below the other |
| 26 | **In a pause none of them shows,** and a ruling waits | |
| 27 | **After one's finish there are no more flags,** but "Others can't touch you" can still come | |
| 28 | **How far to a yellow is said in steps of 50 m,** since a number that runs down draws the eye | Steps of 10 m |
| 29 | **The tone:** 880 Hz with 1320 above it, for 0.4 s, a little louder than one's own engine. It goes by the overall volume. | Another one, or none for blue flags |
| 30 | **A see-through car is drawn at 0.5, and at 0.2 next to one's own.** | The numbers of cars that were put back on a server |
| 31 | **The game may drive races with `--fast`,** so without a clock, if a script drives. Before, only drives alone could. | A check in real time, of over a minute and a half |
| 32 | **`ci.sh same-rules` no longer compares the race with rules second by second** between the compilers, since `races rules check` holds both to the same `JUDGE` | Both, for some seconds more |

**Still open, and only yours:** whether seconds come at all. It can wait until you have driven with the messages.

## 9. Proposed after the owner's first two races

**Nothing here is built or decided.** The owner drove two races with the touring car on 2026-12-27, saw no warning and no penalty, and asked for a ready reference lap, so that time gained off the road counts from the first lap on and costs seconds. If they agree, this section replaces "Time gained off the road" in section 3 and says what step 6 is.

**In short:**

1. **Each car gets a reference lap that the game works out when the race loads.** Whoever is off the road and clearly quicker there than the reference gets seconds, in any lap.
2. **On the Falkenbruchring that will hardly ever happen.** The owner was off the road 12 times in these races, and lost time each time. So a reference alone wouldn't have shown them anything either.
3. **What they would notice** is a line each time all wheels leave the road, and a rule about places: whoever passes somebody off the road gives the place back or gets 5 s. That is also what a reference can't see in the crowd of the first lap.

### Why they saw nothing

| | |
|---|---|
| Off the road with all wheels | 4 times in 82 s, and 8 times in 289 s. Seven of these 8 were in the first lap, where there is no clean lap to compare with. The eighth, for 0.2 s, was at the very end. If each time counts by itself that the wheels come back for less than 1 s, there are a few more. |
| Contact | They hit others at 4.7 and 2.4 m/s. **The game says nothing about any contact today,** also not about a hard one, since the judge misses its goals there (decision 8). |
| Flags | They came in no situation that has one |

### The reference lap

| | |
|---|---|
| What it is | The least time for each piece of 20 m, from the speeds that the car can reach there on a smooth line with all of its grip. `sim/driver` works that out already, for the opponents. |
| For whom | One for each car file in the race, on this track. **Not for each setup:** the gears and the brakes' balance change 200 m by 0.1 s at most. Not for cold tyres either, since they only make a car slower. |
| Where from | **Worked out when the race loads,** on any track: also on the Rabenkamm, the oval, the narrow test track and those to come. No file, and nothing to renew when a car changes. |
| Cost | About 20 ms for each kind of car, on a busy PC, and nothing in a tick. The best line instead of the smooth one takes 5 s, so it would have to be a file for each car and track. |
| The same everywhere | It is made of the same sums as the opponents' plans, which `races rules check` compares between both compilers. The two reference races for `JUDGE` get it too, so a difference shows there. |

**Lap times of the references:**

| | Roadster | GT3 car | Touring car |
|---|---|---|---|
| Falkenbruchring, smooth line, 20 ms | 117.8 s | 94.4 s | 101.2 s |
| Falkenbruchring, best line, 5 s | 116.0 s | 92.9 s | 99.0 s |
| Rabenkamm, smooth line | 122.7 s | 98.2 s | 105.4 s |
| Oval, smooth line | 30.1 s | 24.5 s | 25.9 s |

### Who gained time

| | |
|---|---|
| Begins, ends | As today: from the last wheel off the road until 100 m after coming back |
| Compared with | The reference. If the car's own clean time there, or the least clean times of all cars, are quicker than the reference, then with these. |
| Gained | If it was quicker than that by more than 0.75 s, and by more than 5% of the reference's time for the stretch |
| From when | From the start on. The standing start, cold tyres and the crowd only make a car slower than the reference. |
| Not judged | As today: hit in the 2 s before it left, or shown a yellow flag in the 3 s before. A jump, in less time than at 100 m/s, still counts always, also after a hit. |

**Slower drivers: the reference isn't scaled to their own pace.** That was the idea, and the trials speak against it:

| | Greatest gain in clean driving, 400 m of the first lap, roadster and GT3 car | Gains of 1 s found over 200 m there, with a limit of 0.5 s |
|---|---|---|
| The reference as it is | 0.44 and 0.39 s | 55% and 55% |
| Scaled to the driver's own pace so far: what they reach in their quickest tenth | 0.97 and 0.88 s | 60% and 59% |
| Their own clean lap alone, in later laps | 5.05 and 4.47 s | |

- **A driver's pace so far says little in a race.** Whoever was held up in the queue looks slow, and then "gains" time as soon as the road is free. The more the reference bends to that, the more clean driving it punishes.
- **Their own clean lap is the worst of all as the only measure,** for the same reason. As a second one, which can only excuse, it is right.
- **What this lets through:** somebody who is 1 s slower than the reference on a stretch can win up to 1.75 s there unpunished. The rule about places below is for that.

**Quicker drivers:** nobody is judged who stays on the road. Where they leave it, their own clean laps and those of others excuse them. In clean driving the owner was at most 0.39 s quicker than the reference over 200 m.

### How large the gain has to be

Measured with 40 races of 12 cars and 3 laps for each car, half of them on cold tyres: the computer's drivers from the weakest to the strongest, a careful stranger, and three who look at nobody. **Every stretch of 200 or 400 m that somebody drove without leaving the road was judged as if they had been off it,** so each ruling in it is wrong. The owner's own clean stretches with the touring and GT3 cars were judged as well.

| Clean stretches judged as if off the road | Of 200 m | Greatest gain | Wrong by more than 0.3 s | 0.5 s | 0.75 s and 5% |
|---|---|---|---|---|---|
| Roadster, first lap | 52,295 | 0.33 s | 2 | 0 | **0** |
| Roadster, later laps | 101,037 | 0.39 s | 15 | 0 | **0** |
| GT3 car, first lap | 52,189 | 0.40 s | 6 | 0 | **0** |
| GT3 car, later laps | 100,714 | 0.41 s | 22 | 0 | **0** |
| The same over 400 m, both cars, all laps | 301,305 | 0.61 s | 67 | 20 | **0** |
| The owner, both cars, 100 to 400 m, all laps | 2,617 | 0.53 s | 6 | 1 | **0** |

The limits are always at least 5% of the reference's time, which counts for the long stretches. They overlap, since one begins every 40 m, so there are fewer independent ones than it looks.

And the same stretches with a gain put on top, which should be found:

| Found, with 0.75 s, over 200 m, roadster / GT3 car | Gain of 1 s | 2 s | 3 s |
|---|---|---|---|
| First 500 m | 2 / 2% | 53 / 58% | 95 / 96% |
| 500 to 1,000 m | 14 / 16% | 58 / 58% | 85 / 84% |
| Rest of the first lap | 39 / 40% | 82 / 81% | 96 / 96% |
| Later laps | 49 / 49% | 91 / 90% | 99 / 99% |
| **Missed in the first lap from 1,000 m on** | **6 in 10** | **2 in 10** | **1 in 25** |
| The owner after 1,000 m, touring / GT3 car | 70 / 78% | 100 / 98% | 100 / 100% |

- **A gain of 1 s is found less than half of the time, and one of 3 s nearly always.** Fewer are found the longer the stretch is: of gains of 3 s over 400 m, 4 in 5 in the first lap, and less than half in its first 500 m, where all come from a standstill.
- **A lower limit isn't worth it:** 0.5 s would find 6 to 16 more in 100 gains of 1 s over 200 m, but it has 21 wrong rulings in these stretches, one of them against the owner.
- **It isn't shown for people** other than the owner, nor for real cuts, since the Falkenbruchring has none that is worth it.

### The owner's 12 times off the road

**Nobody would have got a penalty,** with this limit or with none at all: each time was slower than the reference.

| Race | Where, first lap | Off for | Against the reference |
|---|---|---|---|
| 1 | 919 m | 1.7 s | 0.4 s slower |
| 1 | 2,135 m | 11.3 s | 9.4 s slower |
| 1 | 2,768 m | 0.1 s | Not judged: they left the race before the stretch was over |
| 1 | 2,821 m | 2.6 s | The same stretch as the one before |
| 2 | 822 m | 0.8 s | 0.6 s slower |
| 2 | 2,126 m | 8.4 s | 6.6 s slower |
| 2 | 2,352 m | 3.9 s | 1.8 s slower |
| 2 | 2,716 m | 1.6 s | 1.1 s slower |
| 2 | 2,998 m | 0.3 s | 0.3 s slower |
| 2 | 3,225 m | 1.0 s | 0.2 s slower |
| 2 | 4,282 m | 0.2 s | 0.2 s slower |
| 2 | 11,561 m, third lap | 0.2 s | Not judged: the recording ends in it |

Against their own later laps, the best one gained 0.05 s. Ten more times off the road in four older races with the GT3 car were 0.2 to 6.5 s slower too.

### Places won off the road

**New, and the answer to "you can always abuse this in the first lap".** In the crowd nobody drives the reference, so somebody can cut a bend, win three places and still be slower than it. The places show it.

| | |
|---|---|
| Judged | A car that was ahead when this one left the road is behind it 100 m after it came back. It stayed on the road itself, raced, wasn't see-through, didn't slide, touched no wall, and wasn't slower than 0.8 of what is usual there. In the first lap nobody knows what is usual, and it counts if it was never slower than 5 m/s. |
| Not judged | If this car was hit in the 2 s before it left, or had a yellow flag. If the other one was hit in that time. |
| Then | "Give the place back to Anna", for up to 20 s |
| Given back | The other car is ahead again, has left the road, stopped racing or been put back. Nothing more happens. |
| Not given back | 5 s, once for each time off the road |

In the owner's six races this would have happened once in 20 judged times off the road: with the GT3 car at 2,660 m of the first lap, past a car in the queue. Twice more they passed somebody, but one time they had been hit before, and the other time that car was off the road as well. **The computer's drivers and the made-up ones passed nobody on the road that way** in 28 times off, with the roadster and the GT3 car. So a wrong ruling hasn't been seen, but there is little to judge by. It starts as a message.

### The seconds

**Step 6 at its simplest:** only what the judge is sure of, and only alone in the game.

| For | Seconds | Can one still avoid it? |
|---|---|---|
| Time gained off the road | Twice the gain, rounded up to whole seconds, but at most 5 s more than the gain. A gain of 1.2 s costs 3 s. | No. Whoever drives on normally is slower than the reference anyway, so nobody can tell "gave it back" from "drove on". |
| A place won off the road | 5 | Yes, by giving it back within 20 s |
| Contact, flags, being put back | None | |

- **What a player sees:** "You gained 1.2 s off the road: +3 s". The sum stands beside their name in the order, for all to see. The results have the seconds in a column of their own, and go by the time with them.
- **Contact stays out,** also the 5 s for a hit that throws somebody off, until the judge finds more. That needs a try with the drivers' pedals ("What step 1 found").
- **The rules for the results in section 3 stay:** laps first, then the time with the seconds, and the page waits until nobody can change the order any more.
- **"Rules" gets a third choice, "Penalties".** "Warnings" says the same without the seconds.

### "Off the track"

| | |
|---|---|
| Says | "Off the track", in the place of notices, without a tone |
| When | All wheels have been off for 0.3 s, in any lap. It stays until 1 s after a wheel is back. |
| Then | After the 100 m, for 2 s: "No time gained", or the ruling. So one learns that somebody looked. |
| Pushed off | The same line, since it is true and blames nobody. After the 100 m nothing, since nothing is judged. |
| A spin, or upside down | The same. The hint how to get back comes before it. |
| Again within 5 s | The line stays the same one, instead of coming and going |
| Order | After flags and rulings, before all others |
| Counted | No. |

**When does it annoy?** The owner was off 12 times in six minutes, and 4 of these lasted 0.3 s or less. So they would have seen it about 8 times, half a minute apart. That is a lot, but each one was a mistake that they made. Only the player sees it, and with "Rules: Off" nobody does.

**Counting up, as real series do it,** three warnings and then 5 s each time, would be the only one of these rules that the owner would have felt: 10 s in their second race, if a time off the road counts from 0.3 s on. It isn't recommended. Each time off that could be compared had cost them 0.2 to 9.4 s already, and the reference takes care of those who win something. If the owner wants to feel a penalty anyway, this is the way, and it is a decision of its own.

### The limit for a hit from behind

**A hit at 4.7 m/s isn't soft.** It is the speed of a fast run, 17 km/h. The limit is so high because of online races: there a car is shown up to 235 ms late, and a car that brakes hard is then hit by one that did nothing wrong. For cars that brake as hard as the touring and the GT3 car, that makes 4.9 m/s. Alone in the game nothing is late, and 3 m/s are enough for all.

**In these two races it made no difference.** Both hits were corner to corner, where nobody is to blame by condition 2, at any limit.

`races judge` with the limit at 1 m/s, and then counted from each speed on. "Wrong" are hits on a car that braked or lifted for nothing, "found" are those by drivers who look at nobody, after the first lap:

| From | Roadster, wrong | Found | GT3 car, wrong | Found |
|---|---|---|---|---|
| 1 m/s | 13 of 429 | 50 of 182 | 20 of 423 | 65 of 173 |
| 1.5 m/s | 12 of 418 | 40 of 160 | 15 of 413 | 56 of 163 |
| 2 m/s | 3 of 394 | 28 of 133 | 8 of 392 | 47 of 143 |
| 2.5 m/s | 0 of 366 | 20 of 101 | 4 of 374 | 26 of 104 |
| 3 m/s | 0 of 338 | 4 of 72 | 2 of 355 | 24 of 93 |
| 4 m/s | 0 of 291 | 1 of 24 | 0 of 288 | 4 of 44 |
| 4.9 m/s | 0 of 262 | 1 of 18 | 0 of 241 | 4 of 27 |

- **3 m/s would find more hits with the GT3 car,** 24 instead of 4, but blame 2 of 355 wrongly, where the goal is none. For the roadster it is the limit already.
- **Below 3 m/s wrong ones come quickly,** and leaning on each other begins there.
- **Proposed: leave it as it is.** It changes no message today, since contact has none. When contact gets another try, races alone get a limit of their own between 3 and 4 m/s, and online keeps the higher one.

### Work, and tests

| Step | Work | Done when |
|---|---|---|
| 4b. Reference, places and the notice | `sim/driver` gives the times for each piece, `sim/stewards` uses them, `sim/race` makes one for each kind of car, `game` shows the notice and the rulings, as messages. | The table above comes out again from `races judge`: no wrong ruling in clean driving, and all 18 cuts of the infield found. The owner's two races give the list above. The owner has tried it. |
| 6a. Seconds alone in the game | The third choice, the sum in the order, the results | Each case of the results has a test, as step 6 says |
| 6b. Seconds on a server | With step 5, or after it | As step 6 says |

- **`JUDGE` changes,** so recordings of races with the rules on from before can't be played any more, also the owner's two. Those with the rules off stay. Their numbers are written down here.
- **Tests:** unit tests of the judge with a made-up reference: just below and above both limits, in the first lap, with a quicker clean lap, with a hit before. A place won, given back, not given back, and won from a car that is off, slow or was hit. `races judge --few` gets one race of clean cars as if they were off, which would find a reference that is too slow after a change of a car: about 2 s more. `game/check.sh rules` cuts across already, and waits for the notice and the seconds too: about 1 s more.
- **Bugs to plant:** the reference of another car, a reference that begins at the wrong place, the 5% left out, a place won from a car off the road, a place that was given back and still costs 5 s, seconds added twice.
- **When:** after the opponents' repairs in `sim/racecraft`, and before step 5, so that the server gets it once.

### To decide

Each is the recommended choice, and nothing is built before the owner has seen it.

| | Proposed | Instead |
|---|---|---|
| 33 | **A reference lap for each car and track, worked out when the race loads,** also for tracks that nobody has practised on | Files made ahead from the best line. They would allow a limit of 0.5 s, and have to be made again after each change of a car or track. |
| 34 | **It isn't scaled to slower drivers,** and one's own clean lap only excuses | Scaled to the quickest tenth of one's own driving, with a limit of about 1 s |
| 35 | **0.75 s and 5% of the stretch** are free | 0.5 s |
| 36 | **Whoever wins a place off the road gives it back within 20 s, or gets 5 s** | Only time counts. Then cuts in the crowd of the first lap mostly go unpunished. |
| 37 | **Seconds come for time and places won off the road, alone in the game first,** before the server's step. Contact costs nothing. | Seconds only after the second test version, as planned until now |
| 38 | **Time gained can't be given back** by lifting | A bar that counts down while one lifts |
| 39 | **"Off the track" after 0.3 s without a wheel on the road,** without a tone and without a count, and "No time gained" after it | No notice, or only one with a ruling |
| 40 | **No penalty for being off often** | Three times are free, and each further one costs 5 s. It would have cost the owner 10 s in the second race. |
| 41 | **The limit for a hit from behind stays,** and contact has no message, until it gets another try | 3 m/s alone in the game, which blames 2 of 355 wrongly with the GT3 car |
| 42 | **"Penalties" is a third choice, and "Warnings" stays the usual one** until the owner has driven with it | "Penalties" for all at once |

