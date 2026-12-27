//! Opponents that come up behind somebody who drives as nobody told them: whether they run into them.

use driver::{Course, Driver, Hands, Limits, Plan};
use math::Vec3;
use race::{Dice, Order};
use racecraft::{Contest, Seat, Start, Tyres};
use sim::State;
use tb_types::{Aids, DT};

use crate::limits::{follow, side_by_side, Contact, Stranger, STRANGER};
use crate::whole::{Choice, course_of, Ring};

/// What the stranger does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// It brakes earlier and takes the bends more slowly, on a line of its own.
    Early,
    /// It stands beside the road, and drives back onto it.
    Returns,
}

/// Every so many m of a lap alone, how the car was there.
const APART: f64 = 10.0;
/// So many opponents come up behind it, and how strong they are.
const SHARES: [f64; 3] = [1.0, 0.97, 0.94];
/// How long a trial takes in ticks.
const EARLY: u64 = 30_000;
const RETURNS: u64 = 12_000;
/// It sets off when the first one still needs so many s to get to it: at least, and so much more.
const SETS_OFF: (f64, f64) = (2.4, 1.6);

struct Lab {
    ring: Ring,
    course: Course,
    limits: Limits,
    line: Plan,
    /// Of an opponent's car alone, and of the stranger.
    quick: Vec<(State, f64)>,
    slow: Vec<(State, f64)>,
}

/// A flying lap of whoever has the first seat.
fn lap(ring: &Ring, mut person: impl FnMut(&Contest) -> Order) -> Result<Vec<(State, f64)>, String> {
    let length = ring.circuit.track().info().length;
    let start = Start { seats: vec![Seat::Person(ring.car())], grid: vec![0], laps: 3, tyres: Tyres::Warm, seed: 0 };
    let mut contest = ring.contest(&start)?;
    let mut states = Vec::new();
    while contest.field().time() < 500_000 {
        let order = person(&contest);
        contest.step(&[order]);
        let past = contest.field().runners()[0].progress().metres() - length;
        if past >= length {
            return Ok(states);
        }
        if past >= states.len() as f64 * APART {
            states.push((contest.field().states()[0].clone(), past));
        }
    }
    Err(String::from("a car doesn't get round alone"))
}

impl Lab {
    fn new(car: &Choice) -> Result<Lab, String> {
        let ring = Ring::real(car)?;
        let course = course_of(ring.circuit.track());
        let limits = Limits::of(&ring.car());
        let line = ring.circuit.plan_beside(1.0, &[]);
        let mut driver = Driver::new(&limits, &sim::info(&ring.car()), Hands::QUICK, DT);
        let quick = lap(&ring, |contest| {
            let mut input = driver.drive(&line, contest.field().runners()[0].snapshot());
            input.aids = Aids::ALL;
            Order { input, ..Order::NONE }
        })?;
        let mut stranger = Stranger::new(&ring);
        let slow = lap(&ring, |contest| stranger.order(contest))?;
        Ok(Lab { ring, course, limits, line, quick, slow })
    }

    /// One trial: the hits on the stranger, and those of the opponents among each other.
    fn trial(&self, kind: Kind, turn: u64) -> Result<Vec<Contact>, String> {
        let length = self.course.length;
        let mut dice = Dice::new(turn ^ 0x5eed);
        let mut share = |parts: u64| dice.below(parts) as f64 / parts as f64;
        // Evenly spread, however many there are.
        let spot = (turn as f64 * 0.618_034).fract() * length;
        let at = |states: &[(State, f64)], metres: f64| -> (State, f64) {
            let (state, past) = &states[(metres.rem_euclid(length) / APART) as usize % states.len()];
            (state.clone(), past + length * ((metres - past) / length).round())
        };
        let mut seats = vec![Seat::Person(self.ring.car())];
        seats.extend(SHARES.map(Seat::Driver));
        let start = Start { seats, grid: (0..SHARES.len() + 1).collect(), laps: 5, tyres: Tyres::Warm, seed: turn };
        let mut cars = Vec::new();
        let mut gap = 0.0;
        if kind == Kind::Early {
            cars.push(at(&self.slow, spot + length));
            gap = 15.0 + 25.0 * share(100);
        } else {
            let centre = self.ring.circuit.track().centre(spot);
            let is_left = turn % 2 == 0;
            let (side, width) = if is_left { (1.0, centre.width_left) } else { (-1.0, centre.width_right) };
            let place = centre.position + centre.left * (side * (width + 0.5 + 1.5 * share(100)));
            // It looks along the road, or right across it.
            let angle = 0.3 + 1.0 * share(100);
            let across = centre.left * (side * elementary::sin(angle));
            let forward: Vec3 = centre.forward * elementary::cos(angle) - across;
            cars.push((sim::standing(&self.ring.car(), self.ring.circuit.track(), place, forward), spot + length));
            gap = 220.0;
        }
        for _ in SHARES {
            cars.push(at(&self.quick, spot + length - gap));
            gap += 12.0 + 20.0 * share(100);
        }
        let contest = self.ring.contest(&start)?.moving(&cars);
        let sets_off = SETS_OFF.0 + SETS_OFF.1 * share(100);
        let mut stranger = Stranger::new(&self.ring);
        let mut driver = Driver::new(&self.limits, &sim::info(&self.ring.car()), Hands::QUICK, DT);
        let mut has_set_off = false;
        let lasts = if kind == Kind::Early { EARLY } else { RETURNS };
        let found = follow(
            &self.ring,
            contest,
            |contest| {
                if kind == Kind::Early {
                    return stranger.order(contest);
                }
                let runners = contest.field().runners();
                let away = |seat: usize| runners[STRANGER].progress().metres() - runners[seat].progress().metres();
                let speed = |seat: usize| runners[seat].snapshot().body.velocity.length();
                has_set_off |= (1..runners.len()).any(|seat| away(seat) > 0.0 && away(seat) < sets_off * speed(seat));
                let mut input = driver.drive(&self.line, runners[STRANGER].snapshot());
                input.aids = Aids::ALL;
                if !has_set_off {
                    (input.throttle, input.brake) = (0.0, 1.0);
                }
                Order { input, ..Order::NONE }
            },
            |contest| contest.field().time() > lasts,
        )?;
        Ok(found.contacts.into_iter().filter(|contact| contact.behind != STRANGER && contact.speed > 0.5).collect())
    }
}

/// A contact is hard above this, in m/s, and this share of the trials may have one. Some can't be avoided: the stranger drives
/// onto the road in front of cars that come at up to 60 m/s.
const HARD: f64 = 5.0;
const MOST: f64 = 0.1;

/// `races strangers [COUNT [FROM]] [trace]`: in at most one trial of ten may there be a hard contact.
pub fn strangers(car: &Choice, words: &[String]) -> Result<(), String> {
    let traces = words.last().is_some_and(|word| word == "trace");
    let numbers: Result<Vec<u64>, _> = words[..words.len() - traces as usize].iter().map(|word| word.parse()).collect();
    let (count, from) = match numbers.map_err(|_| "see src/main.rs")?[..] {
        [] => (128, 0),
        [count] => (count, 0),
        [count, from] => (count, from),
        _ => return Err(String::from("see src/main.rs")),
    };
    let lab = Lab::new(car)?;
    let mut is_good = true;
    for kind in [Kind::Early, Kind::Returns] {
        let (mut hits, mut others, mut hard) = (0, 0, 0);
        let mut hardest = 0.0_f64;
        for (i, found) in side_by_side(count, |i| lab.trial(kind, from + i)).into_iter().enumerate() {
            let found = found?;
            for hit in &found {
                *(if hit.ahead == STRANGER { &mut hits } else { &mut others }) += 1;
                hardest = hardest.max(hit.speed);
                if traces {
                    println!("  {kind:?} {}: {hit:.1?}", from + i as u64);
                }
            }
            hard += found.iter().any(|hit| hit.speed > HARD) as u32;
        }
        println!(
            "{kind:?}: {hits} contacts with the stranger in {count} trials and {others} with others, at up to {hardest:.1} m/s; \
             in {hard} trials above {HARD:.0} m/s"
        );
        is_good &= hard as f64 <= MOST * count as f64;
    }
    if is_good { Ok(()) } else { Err(String::from("too many hard contacts with a stranger")) }
}
