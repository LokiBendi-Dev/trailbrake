//! What reaches the rim from a road with small bumps: on a practised lap, in stops, and with nobody at the rim. Each time on
//! a smooth road, on the track as it is, and with the strongest bumps all around.

use crate::base::{tuning_of, Wheel, HALF_RANGE, USUAL};
use crate::steering_of;
use driver::{Course, Driver, Hands, Limits, Origin, Plan, PractisedLine, Station};
use sim::{Car, Observer};
use tb_types::{Aids, ControlInput, Lap, SurfaceKind, TrackPoint, DT};
use track::{Centre, Track};

const STRAIGHT: usize = 0;
const CORNER: usize = 1;
const BRAKES: usize = 2;

/// What is quicker than about 5 Hz, since the slower part is the car's own.
#[derive(Default)]
struct Quick {
    slow: [f64; 2],
}

impl Quick {
    fn next(&mut self, x: f64) -> f64 {
        let share = DT / (DT + 1.0 / (std::f64::consts::TAU * 5.0));
        let mut rest = x;
        for slow in &mut self.slow {
            *slow += (rest - *slow) * share;
            rest -= *slow;
        }
        rest
    }
}

#[derive(Default)]
struct Felt {
    time: f64,
    sums: [f64; 3],
    counts: [f64; 3],
    jump: f64,
    most: f64,
    air: u32,
    off: u32,
    took: f64,
}

fn lap(car: &Car, track: &Track, plan: &Plan, limits: &Limits) -> Felt {
    let steering = steering_of(car);
    let ratio = steering.arm * steering.lock / HALF_RANGE;
    let mut state = sim::standing(car, track, track.info().start, track.info().start_facing);
    let mut observer = Observer::new(car);
    let mut snapshot = observer.begin(car, track, &state);
    let mut driver = Driver::new(limits, &sim::info(car), Hands::QUICK, DT);
    let mut timer = timing::Timer::new(track.info());
    let (mut felt, mut quick) = (Felt::default(), Quick::default());
    let (mut before, mut laps, mut last, mut steps) = (0, 0, 0.0, 0.0);
    for _ in 0..400_000 {
        let mut input = driver.drive(plan, &snapshot);
        input.aids = Aids::ALL;
        let began = std::time::Instant::now();
        let result = sim::step(car, track, &mut state, &input);
        felt.took += began.elapsed().as_secs_f64() * 1e6;
        steps += 1.0;
        let Ok(feedback) = result else { break };
        snapshot = observer.after(car, track, &state, &input, &feedback);
        let torque = feedback.rack_force * ratio;
        let rest = quick.next(torque);
        let times = timer.after(&snapshot);
        if let Lap::Timed { ticks, .. } = times.lap {
            if ticks < before {
                laps += 1;
                if laps == 2 {
                    felt.time = times.last.map_or(f64::NAN, |last| last.ticks as f64 * DT);
                    break;
                }
            }
            before = ticks;
        }
        if laps == 1 {
            let push = snapshot.acceleration.y.abs();
            let part = if input.brake > 0.2 { Some(BRAKES) } else if push < 1.0 { Some(STRAIGHT) } else if push > 5.0 { Some(CORNER) } else { None };
            if let Some(part) = part {
                felt.sums[part] += rest * rest;
                felt.counts[part] += 1.0;
            }
            felt.jump = felt.jump.max((torque - last).abs());
            felt.most = felt.most.max(torque.abs());
            felt.air += feedback.loads.iter().any(|&load| load <= 0.0) as u32;
            felt.off += snapshot.wheels.iter().any(|w| !matches!(w.surface, SurfaceKind::Asphalt | SurfaceKind::Kerb)) as u32;
        }
        last = torque;
    }
    if felt.time == 0.0 {
        felt.time = f64::NAN;
    }
    felt.took /= steps;
    felt
}

/// A full pedal from this speed in m/s, on the longest straight, mean and worst of 12 places: m to 1 m/s.
fn stops(car: &Car, track: &Track, speed: f64, from: f64, aids: Aids) -> (f64, f64) {
    let (mut sum, mut worst) = (0.0, 0.0_f64);
    for place in 0..12 {
        let at = TrackPoint { distance: from + 3.7 * place as f64, offset: 1.0 };
        let centre = track.centre(at.distance);
        let mut state = sim::standing(car, track, track.ground_at(at).point, centre.forward);
        state.chassis.velocity = centre.forward * speed;
        let radius = [car.chassis.front.tyre_radius, car.chassis.front.tyre_radius, car.chassis.rear.tyre_radius, car.chassis.rear.tyre_radius];
        state.powertrain.wheel_spin = radius.map(|radius| speed / radius);
        state.powertrain.gear = 0;
        state.powertrain.next_gear = 0;
        let mut way = 0.0;
        for tick in 0..20_000 {
            let brake = if tick < 300 { 0.0 } else { 1.0 };
            if sim::step(car, track, &mut state, &ControlInput { brake, aids, ..ControlInput::NONE }).is_err() {
                way = f64::NAN;
                break;
            }
            let now = state.chassis.velocity.length();
            way += if tick < 300 { 0.0 } else { now * DT };
            if now < 1.0 {
                break;
            }
        }
        sum += way;
        worst = worst.max(way);
    }
    (sum / 12.0, worst)
}

/// Lets go of a rim at a speed on the straight. How far it goes from the middle in the last of 4 s, in degrees.
fn free(car: &Car, track: &Track, speed: f64, from: f64, strength: f64) -> f64 {
    let at = TrackPoint { distance: from, offset: 1.0 };
    let centre = track.centre(from);
    let mut state = sim::standing(car, track, track.ground_at(at).point, centre.forward);
    state.chassis.velocity = centre.forward * speed;
    state.powertrain.wheel_spin = [speed / car.chassis.front.tyre_radius; 4];
    state.powertrain.gear = 0;
    state.powertrain.next_gear = 0;
    let mut wheel = Wheel::new(USUAL, tuning_of(&USUAL, strength), steering_of(car));
    let mut far = 0.0_f64;
    for tick in 0..4000 {
        let input = ControlInput { steering: wheel.steering(), ..ControlInput::NONE };
        let force = sim::step(car, track, &mut state, &input).map_or(0.0, |f| f.rack_force);
        wheel.step(force, state.chassis.velocity.length(), 0.0);
        if tick >= 3000 {
            far = far.max(wheel.device.angle.abs());
        }
    }
    far.to_degrees()
}

/// The track's file with these rows of bumps instead of its own, or without any.
fn with_bumps(text: &str, rows: &str) -> String {
    let mut result = String::new();
    let mut is_in = false;
    for line in text.lines() {
        if line.starts_with('[') {
            is_in = line == "[bumps]";
        }
        if !is_in {
            result.push_str(line);
            result.push('\n');
        }
    }
    if !rows.is_empty() {
        result.push_str(&format!("\n[bumps]\npattern = 1\ncolumns = distance, strength\n{rows}\n"));
    }
    result
}

pub fn road(name: &str, place: &str) {
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let text = read(&format!("content/cars/{name}.car"));
    let car = garage::load("", &text).unwrap();
    let track_text = read(&format!("content/tracks/{place}.track"));
    let even_text = with_bumps(&track_text, "");
    let even = track::parse_track(&even_text).unwrap();
    let own = track::parse_track(&track_text).unwrap();
    let full = track::parse_track(&with_bumps(&track_text, "0, 1")).unwrap();
    let roads = [("smooth", &even), ("own", &own), ("full", &full)];
    let limits = Limits::of(&car);
    let course = Course::new(even.info().length, |distance| {
        let Centre { position, forward, left, width_left, width_right, .. } = even.centre(distance);
        Station { distance, position, forward, left, width_left, width_right }
    });
    let line = PractisedLine::read(&read(&format!("content/tracks/{place}.{name}.line")), &Origin::of(&even_text, &text), &course, limits.width);
    let plan = line.unwrap_or_else(|error| panic!("the practised line: {error}")).plan(&course, &limits, 1.0);
    let (mut from, mut longest, mut run) = (0.0, 0.0, 0.0);
    for i in 0..(even.info().length as usize) {
        if even.centre(i as f64).curvature.abs() < 2e-4 { run += 1.0 } else { run = 0.0 }
        if run > longest {
            (longest, from) = (run, i as f64 - run);
        }
    }
    println!("{name} at {place}; straight of {longest} m from {from}");
    println!("road   |  lap s | rim N m at 100%, above 5 Hz: straight corner brakes | jump/ms  most | air ms off ms | us/step");
    for (word, track) in roads {
        let felt = lap(&car, track, &plan, &limits);
        let rms = |part: usize| (felt.sums[part] / felt.counts[part].max(1.0)).sqrt();
        println!(
            "{word:6} | {:6.2} | {:36.3} {:6.3} {:6.3} | {:7.3} {:5.1} | {:6} {:6} | {:.3}",
            felt.time, rms(0), rms(1), rms(2), felt.jump, felt.most, felt.air, felt.off, felt.took
        );
    }
    println!("road   | stops, mean and worst in m, ABS / none: 30 km/h, 50, 100, 160 | hands off at 40, 60 m/s: 40%, 100% in degrees");
    for (word, track) in roads {
        let mut words = String::new();
        for speed in [30.0, 50.0, 100.0, 160.0] {
            for aids in [Aids::ALL, Aids::NONE] {
                let (mean, worst) = stops(&car, track, speed / 3.6, from + 20.0, aids);
                words += &format!(" {mean:.1} {worst:.1} /");
            }
            words += " |";
        }
        for speed in [40.0, 60.0] {
            for strength in [0.4, 1.0] {
                words += &format!(" {:.1}", free(&car, track, speed, from + 20.0, strength));
            }
        }
        println!("{word:6} |{words}");
    }
    println!("with hands on a made-up base of 20 N m: road, hands, strength | lap s | m off the line | ms off the road | locked");
    let base = crate::base::Base { most: 20.0, ..USUAL };
    for (word, track) in roads {
        for (hands, is_firm) in [("firm", true), ("loose", false)] {
            for strength in [0.4, 1.0] {
                let arms = if is_firm { crate::laps::FIRM } else { crate::laps::LOOSE };
                let driven = crate::laps::drive(&car, track, &plan, &limits, Some((base, strength, arms)));
                println!("{word:6} {hands:5} {strength} | {:.2} | {:.2} | {} | {}", driven.time.unwrap_or(f64::NAN), driven.worst, driven.off_ticks, driven.locked);
            }
        }
    }
}
