//! What the judge would say of clean driving. Every stretch that somebody drove without leaving the road is judged as if
//! they had been off it all the way, so each gain that it finds is wrong. With a gain put on top, it should find it.

use car_file::{Garage, Setup, Value, VALUES};
use driver::{Driver, Hands, Limits, Plan};
use race::{Dice, Fate, Phase};
use racecraft::{field_of, Contest, Seat, Start, Tyres};
use stewards::Measure;
use tb_types::DT;

use crate::judge::Hand;
use crate::limits::{side_by_side, Stranger};
use crate::watch::Watcher;
use crate::whole::{course_of, read, Choice, Ring};

/// Of the first race. Those of `judge` are others.
const SEED: u64 = 20_000;
const CARS: usize = 12;
/// How many pieces of the lap a stretch has, of about 20 m each.
const LONG: [usize; 4] = [5, 10, 20, 40];
/// So many pieces before and after it have to be clean too.
const AROUND: usize = 3;
/// Where a stretch begins, in m: these, then the rest of the first lap, then all later ones.
const PARTS: [f64; 2] = [500.0, 1_000.0];
const GAINS: [f64; 3] = [1.0, 2.0, 3.0];

/// One stretch.
struct Stretch {
    long: usize,
    part: usize,
    /// Of whom, for a look at the greatest one.
    who: String,
    is_person: bool,
    /// In m.
    at: f64,
    /// How much it was quicker than what it is compared with, and how much of that is free, in s.
    gained: f64,
    free: f64,
}

/// One car on its way, by the pieces since the line at the start. The first ones are before the line.
struct Way {
    /// When it came to each, in s, and whether it left the road or was put back since the one before.
    times: Vec<(f64, bool)>,
    first: i64,
    measures: Vec<(usize, usize, Measure)>,
}

impl Way {
    fn stretches(&self, size: f64, lap: f64, who: &str, is_person: bool) -> Vec<Stretch> {
        let mut found = Vec::new();
        for &(from, long, measure) in &self.measures {
            let (begins, ends) = ((from + 1).saturating_sub(AROUND), from + long + AROUND);
            if ends >= self.times.len() || self.times[begins..=ends].iter().any(|time| time.1) {
                continue;
            }
            let at = (self.first + from as i64) as f64 * size;
            let part = if at >= lap { 3 } else { PARTS.iter().filter(|&&part| at >= part).count() };
            let gained = measure.time - (self.times[from + long].0 - self.times[from].0);
            found.push(Stretch { long, part, who: String::from(who), is_person, at, gained, free: measure.free });
        }
        found
    }
}

/// The setup with which this car would be quickest on the line, by its limits: each value at one of its ends, as far as
/// the car is allowed to go.
fn quickest(garage: &Garage, time: impl Fn(&sim::Car) -> f64) -> sim::Car {
    let mut best = (time(garage.car()), garage.car().clone());
    for ends in 0..1_u32 << VALUES {
        let mut setup = Setup::new("Quickest");
        for value in Value::ALL {
            let end = garage.range(value).map(|range| if ends >> value as u32 & 1 == 0 { range.least } else { range.most });
            setup.values[value as usize] = end;
        }
        let car = garage.car_with(&garage.fit(&setup));
        let took = time(&car);
        if took < best.0 {
            best = (took, car);
        }
    }
    best.1
}

/// By turns: only the computer's drivers, twice, then with a careful person, and with three who look at nobody. People who
/// have a car of their own are always these three.
fn race(ring: &Ring, own: &[sim::Car; 3], is_other: bool, careful: &Stranger, seed: u64) -> Result<Vec<Stretch>, String> {
    let kind = if is_other { 3 } else { seed % 4 };
    let tyres = if seed % 8 < 4 { Tyres::Cold } else { Tyres::Warm };
    let people = [0, 0, 1, 3][kind as usize];
    let grips = [0.70 + 0.02 * (seed / 4 % 5) as f64, 0.84, 0.96];
    // The careful one knows only the opponents' car.
    let car = |seat: usize| if kind == 2 { ring.car() } else { own[seat].clone() };
    let shares = field_of((seed * 13 % 100) as f64, CARS - people, seed);
    let mut seats: Vec<Seat> = (0..people).map(|seat| Seat::Person(car(seat))).collect();
    seats.extend(shares.iter().map(|share| Seat::Driver(*share)));
    let mut grid: Vec<usize> = (0..CARS).collect();
    Dice::new(seed.wrapping_mul(77)).shuffle(&mut grid);
    let start = Start { seats, grid, laps: 3, tyres, seed };
    let mut contest = Contest::new(&ring.circuit, &start).map_err(|refusal| refusal.to_string())?;
    let course = course_of(ring.circuit.track());
    let offsets: Vec<f64> = course.stations.iter().map(|station| ring.circuit.offset(station.distance)).collect();
    let mut hands: Vec<Hand> = (0..people)
        .map(|seat| {
            let (car, limits) = (car(seat), Limits::of(&car(seat)));
            let driver = Driver::new(&limits, &sim::info(&car), Hands::QUICK, DT);
            Hand { driver, plan: Plan::along(&course, &limits, &offsets, grips[seat]), stood: 0 }
        })
        .collect();
    let mut careful = careful.clone();
    let mut watcher = Watcher::new(&contest);
    let size = course.length / contest.race().pieces() as f64;
    let mut ways: Vec<Way> = (0..CARS).map(|_| Way { times: Vec::new(), first: 0, measures: Vec::new() }).collect();
    let (mut is_spoilt, mut epochs) = ([false; CARS], [0; CARS]);
    while !matches!(contest.field().phase(), Phase::Over | Phase::Ended) && contest.field().tick() < 1_500_000 {
        let orders = match kind {
            2 => vec![careful.order(&contest)],
            _ => hands.iter_mut().enumerate().map(|(seat, hand)| hand.order(&contest, seat).unwrap_or(race::Order::NONE)).collect(),
        };
        contest.step(&orders);
        watcher.see(&contest);
        let time = contest.field().time();
        for (seat, runner) in contest.field().runners().iter().enumerate().filter(|_| time > 0) {
            let way = &mut ways[seat];
            let shown = watcher.places.last[seat];
            is_spoilt[seat] |= !shown.is_racing || shown.is_off || shown.epoch != epochs[seat];
            epochs[seat] = shown.epoch;
            let piece = (shown.metres / size).floor() as i64;
            if way.times.is_empty() {
                // Its own piece has begun already.
                way.first = piece;
                way.times.push((0.0, true));
            }
            // A car that falls back or skips a piece has nothing to tell of these.
            while runner.fate() == Fate::Racing && piece >= way.first + way.times.len() as i64 {
                let from = way.times.len();
                let is_skipped = piece > way.first + from as i64;
                way.times.push((time as f64 * DT, is_spoilt[seat] || is_skipped));
                is_spoilt[seat] = false;
                let at = (way.first + from as i64) as f64 * size;
                for long in LONG.into_iter().filter(|_| from % 2 == 0 && !is_skipped) {
                    if let Some(measure) = watcher.stewards().measure(seat, at, at + long as f64 * size) {
                        way.measures.push((from, long, measure));
                    }
                }
            }
        }
    }
    let who = |seat: usize| match seat {
        0 if kind == 2 => String::from("the careful one"),
        _ if seat < people => format!("a hand at {:.2}", grips[seat]),
        _ => format!("a driver at {:.2}", shares[seat - people]),
    };
    let found = ways.iter().enumerate().flat_map(|(seat, way)| way.stretches(size, course.length, &format!("{} in {seed}", who(seat)), seat < people));
    Ok(found.collect())
}

/// `races clean [COUNT [CAR]]`
pub fn clean(choice: &Choice, words: &[String]) -> Result<(), String> {
    let count = words.first().map_or(Ok(8), |word| word.parse::<u64>().map_err(|error| format!("{word}: {error}")))?;
    let ring = Ring::real(choice)?;
    let text = match words.get(1) {
        Some(name) => read(&format!("content/cars/{name}.car"))?,
        None => String::from(ring.files.car.text()),
    };
    let garage = car_file::parse_garage(&text).map_err(|error| error.to_string())?;
    let course = course_of(ring.circuit.track());
    let offsets: Vec<f64> = course.stations.iter().map(|station| ring.circuit.offset(station.distance)).collect();
    let time = |car: &sim::Car| Plan::along(&course, &Limits::of(car), &offsets, 1.0).time;
    let quick = quickest(&garage, time);
    println!("  a lap at the limit takes {:.2} s, and {:.2} s with the quickest setup", time(garage.car()), time(&quick));
    let lively = garage.presets().last().map_or(garage.car().clone(), |setup| garage.car_with(setup));
    // The first one in the race has the setup that counts for its kind, if the opponents drive another one.
    let own = [garage.car().clone(), lively, quick];
    let careful = Stranger::new(&ring);
    let mut found = Vec::new();
    for race in side_by_side(count, |i| race(&ring, &own, words.len() > 1, &careful, SEED + i)) {
        found.extend(race?);
    }
    let parts = ["the first 500 m", "to 1,000 m", "the first lap", "later laps"];
    let mut wrong = 0;
    for (part, name) in parts.iter().enumerate() {
        for long in LONG {
            let all: Vec<&Stretch> = found.iter().filter(|stretch| (stretch.part, stretch.long) == (part, long)).collect();
            let Some(most) = all.iter().max_by(|a, b| a.gained.total_cmp(&b.gained)) else { continue };
            let ruled = |more: f64| all.iter().filter(|stretch| stretch.gained + more > stretch.free).count();
            wrong += ruled(0.0);
            let shares = GAINS.map(|gain| format!("{:3.0}%", 100.0 * ruled(gain) as f64 / all.len() as f64)).join(" ");
            let Stretch { who, at, gained, .. } = most;
            println!(
                "  {name:15} {:3} m: {:6} stretches, {:3} wrong, at most {gained:5.2} s; of 1, 2 and 3 s it finds {shares}; {who} at {at:.0} m",
                20 * long, all.len(), ruled(0.0)
            );
        }
    }
    for (is_person, name) in [(true, "people"), (false, "the computer's drivers")] {
        for is_first in [true, false] {
            let all: Vec<&Stretch> = found.iter().filter(|it| it.is_person == is_person && (it.part < 3) == is_first).collect();
            let ruled = all.iter().filter(|stretch| stretch.gained > stretch.free).count();
            println!("  {name}, {}: {ruled} of {} wrong", if is_first { "first lap" } else { "later laps" }, all.len());
        }
    }
    println!("  {wrong} of {} clean stretches in {count} races were ruled", found.len());
    Ok(())
}
