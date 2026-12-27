//! Traction control: full throttle from rest and out of corners, with the bare car beside it.

use crate::aided::{DAMP, DRY, GRASS, GRAVEL, Patch, Trip, pedals};
use crate::drive::{Driver, rolling, speed, yaw_rate};
use crate::estimate::{Estimate, KMH};
use crate::hills::full_stick;
use crate::report::Report;
use math::clamp;
use sim::{Car, State};
use tb_types::{Aids, ControlInput, DT, Surface};

const CONTROLLED: Aids = Aids { has_abs: false, has_traction_control: true };

pub fn traction(car: &Car, report: &mut Report) {
    launches(car, report);
    corners(car, report);
    full_sticks(car, report);
    others(car, report);
}

/// Seconds from rest to `kmh` with the foot down.
fn launch(car: &Car, surface: Surface, kmh: f64, aids: Aids, tick: f64) -> f64 {
    let mut trip = Trip::new(car, Patch::of(surface), sim::initial(car), aids);
    trip.tick = tick;
    let mut driver = Driver::new(car);
    while speed(&trip.state) < kmh * KMH && trip.seconds < 40.0 {
        driver.shift_up_if_due(&trip.state);
        if !trip.step(driver.input(0.0, 1.0, 0.0)) {
            return f64::NAN;
        }
    }
    trip.seconds
}

fn launches(car: &Car, report: &mut Report) {
    report.title("traction: full throttle from rest");
    let cases = [
        ("asphalt, to 100 km/h", DRY, 100.0, 5.8, 0.1),
        ("damp asphalt, to 100 km/h", DAMP, 100.0, 6.7, 0.0),
        ("grass, to 60 km/h", GRASS, 60.0, 9.5, 0.0),
        ("gravel, to 30 km/h", GRAVEL, 30.0, 6.4, 0.0),
    ];
    let mut most = 0.0_f64;
    for (name, surface, kmh, limit, slower) in cases {
        let bare = launch(car, surface, kmh, Aids::NONE, DT);
        let aided = launch(car, surface, kmh, CONTROLLED, DT);
        report.note(&format!("{name}: {bare:.2} s without it"));
        report.of("Traction control").at_most(name, aided, (bare + slower).min(limit), "s");
        most = most.max((launch(car, surface, kmh, CONTROLLED, 0.5 * DT) / aided - 1.0).abs());
    }
    report.at_most("half the tick: most that a launch changes", 100.0 * most, 2.0, "%");
}

/// Near the limit in second gear, and then the foot down for 3 s with the steering held. It gives the most that the car
/// slid in degrees, and its speed in km/h.
fn out_of_corner(car: &Car, surface: Surface, kmh: f64, side: f64, aids: Aids) -> (f64, f64) {
    const SHARE: f64 = 0.92;
    const LATERAL_GRIP: f64 = 9.4;
    let driver = Driver::new(car);
    let mut trip = Trip::new(car, Patch::of(surface), rolling(car, kmh * KMH, 2), aids);
    let goal = SHARE * LATERAL_GRIP * surface.grip;
    let mut hand = 0.0;
    while trip.seconds < 4.0 {
        let turning = (yaw_rate(&trip.state) * speed(&trip.state)).abs();
        hand = clamp(hand + 0.6 * DT * (goal - turning) / goal, 0.0, 0.5);
        if !trip.step(pedals(side * hand, driver.hold(&trip.state, kmh * KMH), 0.0)) {
            return (f64::NAN, f64::NAN);
        }
    }
    trip.look_anew();
    trip.go_on(7.0, |_| pedals(side * hand, 1.0, 0.0));
    (trip.slid, trip.speed() / KMH)
}

fn corners(car: &Car, report: &mut Report) {
    report.title("traction: full throttle in second gear in a tight turn, with the steering held");
    // A limiter that sees the true slip goes from 45 and 55 km/h to 64 and 78, or 62 and 74 on damp asphalt.
    let cases = [
        ("asphalt, 45 km/h", DRY, 45.0, 57.0, 10.0),
        ("asphalt, 55 km/h", DRY, 55.0, 75.0, 10.0),
        ("asphalt, 65 km/h", DRY, 65.0, 86.0, 10.0),
        ("damp asphalt, 45 km/h", DAMP, 45.0, 60.0, 10.0),
        ("damp asphalt, 55 km/h", DAMP, 55.0, 66.0, 10.0),
        ("damp asphalt, 65 km/h", DAMP, 65.0, 72.0, 10.0),
        ("damp asphalt, 75 km/h", DAMP, 75.0, 73.0, 14.0),
        ("grass, 40 km/h", GRASS, 40.0, 40.0, 10.0),
    ];
    for (name, surface, kmh, least, most) in cases {
        let (bare, _) = out_of_corner(car, surface, kmh, 1.0, Aids::NONE);
        let (slid, after) = out_of_corner(car, surface, kmh, 1.0, CONTROLLED);
        let (mirrored, _) = out_of_corner(car, surface, kmh, -1.0, CONTROLLED);
        report.note(&format!("{name}: slides {bare:.0} deg without it"));
        report.of("Traction control").at_most(&format!("{name}: slides"), slid, most, "deg");
        report.at_least("  its speed after 3 s", after, least, "km/h");
        report.near("  slides to the other side", mirrored, slid, 0.01, "deg");
    }
}

/// How much faster the two driven wheels turn than the road below them, by its speed, as no control unit can know it.
fn true_slips(car: &Car, state: &State, steering: f64) -> (f64, f64) {
    let own = state.chassis.orientation.inverse().rotate(state.chassis.velocity);
    let (estimate, yaw) = (Estimate::of(car), yaw_rate(state));
    let (first, axle, radius, angle) = if car.powertrain.is_front_driven {
        (0, &car.chassis.front, estimate.front_radius, steering * car.chassis.steering_lock)
    } else {
        (2, &car.chassis.rear, estimate.rear_radius, 0.0)
    };
    let (sin, cos) = elementary::sin_cos(angle);
    let of = |wheel: usize, side: f64| {
        let along = (own.x - yaw * side * 0.5 * axle.track) * cos + (own.y + yaw * axle.position) * sin;
        (state.powertrain.wheel_spin[wheel] * radius - along) / along.abs().max(2.0)
    };
    (of(first, 1.0), of(first + 1, -1.0))
}

/// As on a keyboard: a full stick to the left and the foot down for 3 s. It gives the car's speed at the end in km/h, with
/// the car's traction control, or with a limiter that sees the true slip and keeps it at what the car's data say.
fn full_stick_on(car: &Car, surface: Surface, kmh: f64, is_true: bool) -> f64 {
    let driver = Driver::new(car);
    let mut trip = Trip::new(car, Patch::of(surface), rolling(car, kmh * KMH, 2), if is_true { Aids::NONE } else { CONTROLLED });
    trip.go_on(2.5, |trip| {
        let hand = full_stick(car, trip.speed()) * (trip.seconds / 0.3).min(1.0);
        pedals(hand, driver.hold(&trip.state, kmh * KMH), 0.0)
    });
    let goal = car.aids.traction_control.slip_turning;
    let (mut gas, mut last) = (if is_true { 0.0 } else { 1.0 }, 0.0);
    while trip.seconds < 5.5 {
        let hand = full_stick(car, trip.speed());
        if is_true {
            let (inner, outer) = true_slips(car, &trip.state, hand);
            // The inner front wheel counts for less, as for the control unit.
            let slip = if car.powertrain.is_front_driven { outer.max(0.4 * inner) } else { outer.max(inner) };
            let change = clamp(2.5 * slip / goal - 1.5, 0.0, 1.0) * (slip - last) / DT;
            gas = clamp(gas + DT * clamp(25.0 * (goal - slip) - 5.0 * change, -40.0, 5.0), 0.0, 1.0);
            last = slip;
        }
        if !trip.step(pedals(hand, gas, 0.0)) {
            return f64::NAN;
        }
    }
    trip.speed() / KMH
}

fn full_sticks(car: &Car, report: &mut Report) {
    report.title("traction: a full stick and full throttle, against a limiter that sees the true slip");
    for (name, surface, kmh) in [
        ("asphalt, 40 km/h", DRY, 40.0),
        ("asphalt, 60 km/h", DRY, 60.0),
        ("asphalt, 90 km/h", DRY, 90.0),
        ("damp asphalt, 60 km/h", DAMP, 60.0),
    ] {
        let (after, best) = (full_stick_on(car, surface, kmh, false), full_stick_on(car, surface, kmh, true));
        report.note(&format!("{name}: {best:.0} km/h after 3 s with the true slip"));
        report.of("Traction control").at_least(&format!("{name}: after 3 s"), after, 0.9 * best, "km/h");
    }
}

fn others(car: &Car, report: &mut Report) {
    report.title("traction: shifts, both pedals, reverse and a stalled engine");
    let driver = Driver::new(car);
    let turn = |hand: f64, until: f64| {
        let mut trip = Trip::new(car, Patch::of(DRY), rolling(car, 55.0 * KMH, 2), CONTROLLED);
        trip.go_on(until, |trip| pedals(hand, driver.hold(&trip.state, 55.0 * KMH), 0.0));
        trip.look_anew();
        trip
    };
    let mut trip = turn(0.21, 3.0);
    trip.go_on(6.0, |trip| ControlInput { shift_up: (trip.seconds > 3.6) as u32, ..pedals(0.21, 1.0, 0.0) });
    report.at_most("shifting up in a turn: slides", trip.slid, 10.0, "deg");
    report.at_least("  its speed after 3 s", trip.speed() / KMH, 70.0, "km/h");

    let mut trip = turn(0.18, 2.0);
    let mut hand = 0.18;
    while trip.seconds < 6.0 {
        let goal = if trip.seconds < 2.6 { 0.18 } else if trip.seconds < 3.8 { -0.16 } else { 0.0 };
        hand += clamp(goal - hand, -0.0012, 0.0012);
        if !trip.step(pedals(hand, 1.0, 0.0)) {
            break;
        }
    }
    report.at_most("an S-bend with the foot down: slides", trip.slid, 10.0, "deg");
    report.at_least("  its speed after 4 s", trip.speed() / KMH, 85.0, "km/h");

    let mut trip = Trip::new(car, Patch::of(DRY), rolling(car, 100.0 * KMH, 3), Aids::ALL);
    trip.brake_to(10.0 * KMH, |_| pedals(0.0, 1.0, 1.0));
    report.at_most("both pedals, with ABS: from 100 to 10 km/h", trip.distance, 60.0, "m");
    report.at_most("  longest that a wheel stood", trip.locked, 0.05, "s");

    // The inner rear wheel of a car that is driven in front is in the air then.
    let mut trip = Trip::new(car, Patch::of(DRY), rolling(car, 80.0 * KMH, 3), Aids::ALL);
    let hand = |trip: &Trip<Patch>| 0.8 * full_stick(car, trip.speed());
    trip.go_on(2.0, |trip| pedals(hand(trip) * trip.seconds.min(1.0), driver.hold(&trip.state, 80.0 * KMH), 0.0));
    trip.look_anew();
    trip.brake_to(15.0 * KMH, |trip| pedals(hand(trip), 1.0, 1.0));
    report.at_most("both pedals in a bend: longest that a wheel stood", trip.locked, 0.05, "s");
    report.at_most("  greatest error of the control unit's speed", trip.lost, 1.5, "m/s");

    let backwards = |aids: Aids| {
        let mut trip = Trip::new(car, Patch::of(DRY), sim::initial(car), aids);
        let into = |shift_down: u32, throttle: f64| ControlInput { shift_down, ..pedals(0.0, throttle, 0.0) };
        trip.go_on(0.6, |_| into(1, 0.0));
        trip.go_on(1.2, |_| into(2, 0.0));
        trip.go_on(4.2, |_| into(2, 1.0));
        let speed = -speed(&trip.state);
        let begun = trip.seconds;
        trip.brake_to(0.1, |_| ControlInput { brake: 1.0, ..into(2, 0.0) });
        (speed, trip.seconds - begun)
    };
    let ((bare, _), (fast, stop)) = (backwards(Aids::NONE), backwards(Aids::ALL));
    report.at_least("backwards for 3 s", fast, bare - 0.1, "m/s");
    // Most of the braking is up to the rear wheels, which carry less then.
    report.at_most("  and its stop", stop, 2.2, "s");

    let stalled = |aids: Aids| {
        let mut state = sim::initial(car);
        state.powertrain.is_stalled = true;
        state.powertrain.engine_speed = 0.0;
        let mut trip = Trip::new(car, Patch::of(DRY), state, aids);
        trip.go_on(3.0, |_| pedals(0.0, 1.0, 0.0));
        speed(&trip.state)
    };
    report.at_least("a stalled engine: speed after 3 s", stalled(CONTROLLED), stalled(Aids::NONE) - 0.1, "m/s");
}
