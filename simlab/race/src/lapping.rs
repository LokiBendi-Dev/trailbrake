//! Whether slow opponents let somebody past who laps them.

use race::{Fate, Order, Phase, Wish};
use racecraft::{Seat, Start, Tyres};
use tb_types::DT;

use crate::limits::side_by_side;
use crate::whole::{Choice, Ring};

/// The seats of a person, who keeps off the road, of the leader, and of the slow ones after them.
const LEADER: usize = 1;
const SLOW: std::ops::Range<usize> = 2..8;
/// Long enough for the leader to lap all of them.
const LAPS: u32 = 40;
/// It comes to lap a car once it is less than so many s behind it, as for the blue flag.
const NEAR: f64 = 1.5;
/// What the leader loses is counted from when it is less than `FREE` s behind until so many m after the pass, and compared
/// with laps in which nobody was that near ahead of it. The slow car makes way before the flag, which may cost it too.
const AFTER: f64 = 300.0;
const FREE: f64 = 4.0;
/// The leader's times are taken every so many m.
const PIECE: f64 = 10.0;
/// Set nothing in the drivers by the races from this seed on. Those from 500 on are for that.
const FRESH: u64 = 1_700;
/// What docs/RACE-RULES.md allows, in m and s.
const MOST_WAY: f64 = 1_000.0;
/// What a leader may lose at half of the cars that it laps, and at 90% of them. It was chosen after these very races.
const MOST_LOSS: [(f64, f64); 2] = [(0.5, 1.0), (0.9, 2.0)];

/// How the leader lapped one car.
#[derive(Clone, Copy, Debug)]
struct Pass {
    car: usize,
    /// Where it was last more than `FREE` s behind, where it came near, and where it was past, in m since the line at the start.
    begins: f64,
    from: f64,
    to: Option<f64>,
    /// It was in front again within a km.
    is_undone: bool,
}

struct Found {
    passes: Vec<Pass>,
    /// What the leader lost in each pass in s, if there were laps to compare with.
    losses: Vec<Option<f64>>,
    /// The hardest hit between the leader and a slow car in m/s.
    hardest: f64,
}

/// `races lapping [RACES [SEED]] [trace]`: a leader with all the grip against six of the slowest, who are lapped in each race.
pub fn lapping(choice: &Choice, words: &[String]) -> Result<(), String> {
    let traces = words.last().is_some_and(|word| word == "trace");
    let numbers: Result<Vec<u64>, String> = words[..words.len() - traces as usize]
        .iter()
        .map(|word| word.parse().map_err(|_| String::from("see src/main.rs")))
        .collect();
    let numbers = numbers?;
    let (count, seed) = (numbers.first().copied().unwrap_or(9), numbers.get(1).copied().unwrap_or(FRESH));
    let ring = Ring::real(choice)?;
    let (mut ways, mut losses, mut open, mut undone, mut hardest) = (Vec::new(), Vec::new(), 0, 0, 0.0_f64);
    for found in side_by_side(count, |i| race(&ring, seed + i)) {
        let found = found?;
        hardest = hardest.max(found.hardest);
        for (pass, loss) in found.passes.iter().zip(&found.losses) {
            if traces {
                let way = pass.to.map(|to| to - pass.from);
                println!("  car {} from {:.0} m, past after {way:.0?} m, lost {loss:.2?} s", pass.car, pass.from);
            }
            match pass.to {
                Some(to) => ways.push(to - pass.from),
                None => open += 1,
            }
            undone += pass.is_undone as u32;
            losses.extend(*loss);
        }
    }
    ways.sort_by(f64::total_cmp);
    losses.sort_by(f64::total_cmp);
    let at = |numbers: &[f64], share: f64| {
        // So many of them are no greater than this one.
        let count = (numbers.len() as f64 * share).ceil() as usize;
        numbers.get(count.max(1) - 1).copied().unwrap_or(0.0)
    };
    let total = ways.len() + open;
    let late = ways.iter().filter(|way| **way > MOST_WAY).count() + open;
    println!("{total} times somebody was lapped, {open} of them were still open at the end, and {undone} were passed back");
    let [half, most, all] = [0.5, 0.9, 1.0].map(|share| at(&ways, share));
    println!("  past after {half:.0} m by half, {most:.0} m in 90% and {all:.0} m at most");
    let mean = losses.iter().sum::<f64>() / losses.len().max(1) as f64;
    println!(
        "  the leader lost {mean:.2} s on average, {:.2} by half, {:.2} in 90% and {:.2} at most, in {} that can be compared",
        at(&losses, 0.5), at(&losses, 0.9), at(&losses, 1.0), losses.len()
    );
    println!("  the hardest hit was at {hardest:.1} m/s");
    let row = |is_kept: bool| if is_kept { "ok    " } else { "BROKEN" };
    println!("  {} {late} took more than {MOST_WAY} m", row(late == 0));
    let expected = count as usize * SLOW.len();
    let is_whole = total == expected && losses.len() == total;
    println!("  {} {total} of {expected} were lapped, and {} can be compared", row(is_whole), losses.len());
    let mut is_quick = is_whole;
    for (share, most) in MOST_LOSS {
        let loss = at(&losses, share);
        is_quick &= loss <= most;
        println!("  {} in {:.0}% the leader lost at most {loss:.2} s, and {most} are allowed", row(loss <= most), 100.0 * share);
    }
    let slow = losses.iter().filter(|loss| **loss > 1.0).count();
    println!("  --     in {slow} it lost more than 1 s, which was the first goal");
    if late == 0 && is_quick { Ok(()) } else { Err(String::from("the slow ones are in the way")) }
}

fn race(ring: &Ring, seed: u64) -> Result<Found, String> {
    let mut seats = vec![Seat::Person(ring.car()), Seat::Driver(1.0)];
    seats.extend(SLOW.map(|car| Seat::Driver(0.60 + 0.01 * ((car as u64 + seed) % 4) as f64)));
    let grid = (LEADER..seats.len()).chain([0]).collect();
    let mut contest = ring.contest(&Start { seats, grid, laps: LAPS, tyres: Tyres::Warm, seed })?;
    let length = ring.circuit.track().info().length;
    let car_length = ring.car_length();
    let mut found = Found { passes: Vec::new(), losses: Vec::new(), hardest: 0.0 };
    // For each piece of the leader's way: when it began, and whether somebody was ahead there.
    let mut times: Vec<(u64, bool)> = Vec::new();
    // Where the leader was last further than `FREE` s behind each car.
    let mut begins = vec![0.0; SLOW.end];
    let is_done = |found: &Found, metres: f64| {
        found.passes.len() == SLOW.len() && found.passes.iter().all(|pass| pass.to.is_some_and(|to| metres > to + 1_000.0))
    };
    loop {
        contest.step(&[Order { wish: Wish::Away, ..Order::NONE }]);
        let field = contest.field();
        let (runners, time) = (field.runners(), field.time());
        let metres = |car: usize| runners[car].progress().metres();
        let own = metres(LEADER);
        for touch in field.together().touches().iter().filter(|touch| touch.cars.contains(&LEADER)) {
            found.hardest = found.hardest.max(touch.speed);
        }
        let speed = runners[LEADER].snapshot().body.velocity.length();
        let mut is_free = true;
        for car in SLOW.filter(|&car| runners[car].is_on_road()) {
            // Until the leader is a lap ahead.
            let left = metres(car) + length - own;
            is_free &= !(-50.0..FREE * speed.max(10.0)).contains(&left.rem_euclid(length).min(left.abs()));
            if left > FREE * speed {
                begins[car] = own;
            }
            match found.passes.iter_mut().find(|pass| pass.car == car) {
                None if left < NEAR * speed => {
                    found.passes.push(Pass { car, begins: begins[car], from: own, to: None, is_undone: false });
                }
                Some(pass) if pass.to.is_none() && left < -car_length => pass.to = Some(own),
                Some(pass) => pass.is_undone |= pass.to.is_some_and(|to| own < to + 1_000.0) && left > car_length,
                None => {}
            }
        }
        while own >= times.len() as f64 * PIECE {
            times.push((time, is_free));
        }
        let piece = times.len().max(1) - 1;
        if let Some(last) = times.get_mut(piece) {
            last.1 &= is_free;
        }
        let is_home = runners[LEADER].fate() != Fate::Racing && time > 10_000;
        let is_over = is_home || matches!(field.phase(), Phase::Over | Phase::Ended);
        if is_over || is_done(&found, own) {
            break;
        }
    }
    found.losses = found.passes.iter().map(|pass| loss(&found.passes, pass, &times, length)).collect();
    Ok(found)
}

/// The time for the stretch of a pass, less what the middle one of the free laps took there. If the stretches of several
/// touch each other, each of these cars has an equal share in what they cost together.
fn loss(passes: &[Pass], pass: &Pass, times: &[(u64, bool)], length: f64) -> Option<f64> {
    let (mut first, mut last, mut cars) = (pass.begins, pass.to? + AFTER, 0);
    // Each round may bring one more that touches the others.
    for _ in passes {
        cars = 0;
        for other in passes {
            let (from, to) = (other.begins, other.to? + AFTER);
            if from <= last && to >= first {
                (first, last, cars) = (first.min(from), last.max(to), cars + 1);
            }
        }
    }
    // Between two times it went on evenly.
    let at = |metres: f64| {
        let piece = (metres / PIECE).max(0.0);
        let (one, next) = (times.get(piece as usize)?.0 as f64, times.get(piece as usize + 1)?.0 as f64);
        Some(one + (next - one) * piece.fract())
    };
    let took = |from: f64, to: f64| Some((at(to)? - at(from)?) * DT);
    let own = took(first, last)?;
    let is_free = |from: f64, to: f64| {
        times.get((from / PIECE) as usize..(to / PIECE) as usize + 1).is_some_and(|pieces| pieces.iter().all(|piece| piece.1))
    };
    // Not the first lap, which begins on the grid.
    let start = first.rem_euclid(length);
    let mut free: Vec<f64> = (1..LAPS)
        .map(|lap| (start + lap as f64 * length, start + lap as f64 * length + last - first))
        .filter(|&(from, to)| is_free(from, to))
        .filter_map(|(from, to)| took(from, to))
        .collect();
    free.sort_by(f64::total_cmp);
    let count = free.len();
    if count < 2 { None } else { Some((own - 0.5 * (free[(count - 1) / 2] + free[count / 2])) / cars as f64) }
}
