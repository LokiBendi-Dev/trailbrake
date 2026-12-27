//! Whether an opponent keeps off a car that brakes ahead of it just as well downhill as on the level.

use std::sync::Arc;

use driver::{Course, Driver, Hands, Limits, Plan};
use math::{clamp, vec3};
use race::{Fate, Order};
use racecraft::{Circuit, Contest, Seat, Start, Tyres};
use replay::FileHash;
use tb_types::{Aids, ControlInput, DT};

use crate::judge::stadium;
use crate::limits::{follow, side_by_side};
use crate::whole::{Choice, course_of, files, Marks, Ring};

const STRAIGHT: f64 = 2_600.0;
/// Half the way round in m: a straight and a bend.
const HALF: f64 = STRAIGHT + std::f64::consts::PI * 30.0;
/// The slope is the same from here to there, and grows and ends over so many m.
const STEEP: (f64, f64) = (900.0, 2_100.0);
const RAMP: f64 = 250.0;
/// The one ahead brakes here. Both have had room to get as fast as they are to be.
const BRAKES_AT: f64 = 1_250.0;
/// To each side, so that nobody can pass.
const WIDTH: f64 = 2.0;
/// Its speeds in m/s. The rear one follows at the same.
const SPEEDS: [f64; 8] = [54.0, 50.0, 46.0, 42.0, 38.0, 34.0, 30.0, 25.0];
/// As steep as the Rabenkamm gets.
const SLOPES: [f64; 3] = [0.0, -0.09, 0.09];

/// The height at `at`: along the first straight by this slope, and back along the other one.
fn height(slope: f64, at: f64) -> f64 {
    let way = if at < HALF { at } else { 2.0 * HALF - at };
    // How much of the way is steep up to here, where half of a ramp counts.
    let ramp = |from: f64| {
        let on = clamp(way - from, 0.0, RAMP);
        0.5 * on * on / RAMP + (way - from - RAMP).max(0.0)
    };
    slope * (ramp(STEEP.0 - RAMP) - ramp(STEEP.1))
}

fn ring(real: &Ring, slope: f64) -> Result<Ring, String> {
    let mut text = String::from("[track]\nname = Slope\nsector_starts = 1300\nstart = -12\n\n[centreline]\ncolumns = x, y, z\n");
    let count = (2.0 * HALF / 10.0) as usize;
    for i in 0..count {
        let at = 2.0 * HALF * i as f64 / count as f64;
        let place = stadium(STRAIGHT, at).0 + vec3(0.0, 0.0, height(slope, at));
        text.push_str(&format!("{:.4}, {:.4}, {:.4}\n", place.x, place.y, place.z));
    }
    text.push_str(&format!("\n[profile]\ncolumns = distance, left, right, banking\n0, {WIDTH}, {WIDTH}, 0\n2600, {WIDTH}, {WIDTH}, 0\n"));
    let track = track::parse_track(&text).map_err(|error| error.to_string())?;
    let circuit = Circuit::unpractised(Arc::new(track), &real.car());
    Ok(Ring { files: files(&text, real.files.car.text(), FileHash(0))?, circuit, marks: Marks::NONE, has_rules: false })
}

/// What one car did behind the one that braked.
struct Trial {
    /// When the braking began, in m from nose to nose, and how fast the rear car was then.
    gap: f64,
    speed: f64,
    /// The least gap between nose and tail in m, and the hardest hit in m/s.
    least: f64,
    hit: f64,
}

fn trial(ring: &Ring, wanted: f64, seed: u64) -> Result<Trial, String> {
    let car = ring.car();
    let limits = Limits::of(&car);
    let course: Course = course_of(ring.circuit.track());
    let mut plan = Plan::along(&course, &limits, &vec![0.0; course.stations.len()], 0.8);
    for mark in &mut plan.marks {
        if mark.speed > wanted {
            (mark.speed, mark.acceleration) = (wanted, 0.0);
        }
    }
    let seats = vec![Seat::Person(car.clone()), Seat::Driver(0.95)];
    let start = Start { seats, grid: vec![0, 1], laps: 1, tyres: Tyres::Warm, seed };
    let contest = Contest::new(&ring.circuit, &start).map_err(|refusal| refusal.to_string())?;
    let mut driver = Driver::new(&limits, &sim::info(&car), Hands::QUICK, DT);
    let mut found = Trial { gap: 0.0, speed: 0.0, least: f64::MAX, hit: 0.0 };
    let since = std::cell::Cell::new(0_u64);
    let findings = follow(
        ring,
        contest,
        |contest| {
            let runners = contest.field().runners();
            let (person, other) = (&runners[0], &runners[1]);
            if person.fate() == Fate::Held || !person.is_on_road() {
                return Order::NONE;
            }
            let gap = person.progress().metres() - other.progress().metres();
            let mut input = driver.drive(&plan, person.snapshot());
            if since.get() == 0 && person.progress().metres() > BRAKES_AT {
                (found.gap, found.speed) = (gap, other.snapshot().body.velocity.length());
                since.set(1);
            }
            if since.get() > 0 {
                since.set(since.get() + 1);
                found.least = found.least.min(gap - ring.car_length());
                input = ControlInput { throttle: 0.0, brake: 1.0, ..input };
            }
            input.aids = Aids::ALL;
            Order { input, ..Order::NONE }
        },
        |contest| since.get() > 12_000 || contest.field().time() > 200_000,
    )?;
    if since.get() == 0 {
        return Err(format!("nobody braked from {wanted} m/s"));
    }
    found.hit = findings.contacts.iter().fold(0.0_f64, |most, contact| most.max(contact.speed));
    Ok(found)
}

/// `races slope`: nobody may be hit, whatever the slope.
pub fn slope(car: &Choice) -> Result<(), String> {
    let real = Ring::real(car)?;
    let mut hits = 0;
    for slope in SLOPES {
        let ring = ring(&real, slope)?;
        println!("a slope of {:.0}%", 100.0 * slope);
        for (wanted, found) in SPEEDS.iter().zip(side_by_side(SPEEDS.len() as u64, |i| trial(&ring, SPEEDS[i as usize], i))) {
            let Trial { gap, speed, least, hit } = found?;
            // One that drives more slowly would find nothing.
            if speed < wanted - 2.0 {
                return Err(format!("the car behind drove {speed:.1} m/s and not {wanted}"));
            }
            println!("  braked at {wanted:.0} m/s, {gap:5.1} m ahead of one at {speed:4.1}: {least:5.1} m left, hit at {hit:.1} m/s");
            hits += (hit > 0.0) as u32;
        }
    }
    if hits == 0 { Ok(()) } else { Err(format!("{hits} cars that braked were hit")) }
}
