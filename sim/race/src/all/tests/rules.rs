//! With the rules on. What the judge goes by has its tests in `sim/stewards`. These show that it gets to see the race, and
//! that the race does what it says.

use sim::Presence;
use stewards::{Flag, Kind, Stewards};

use super::*;

fn judge(field: &Field) -> &Stewards {
    field.stewards().unwrap()
}

/// Three cars that are far from each other, 25 s after the start, when yellow flags are shown. The first one stands at
/// 60 m, on a straight.
fn standing(race: &Race) -> Field {
    let mut field = started(race);
    run(race, &mut field, 25_000);
    for (place, at) in [(0, 60.0), (1, 400.0), (2, 600.0)] {
        put(race, &mut field, place, at, 0.0);
    }
    run(race, &mut field, 3);
    field
}

/// Keeps cars at these speeds along the track, whatever slows them.
fn hold(race: &Race, field: &mut Field, ticks: u64, cars: &[(usize, f64)]) {
    for _ in 0..ticks {
        for &(place, speed) in cars {
            let at = field.runners()[place].place().unwrap().distance;
            field.states[place].chassis.velocity = race.track().centre(at).forward * speed;
        }
        race.step(field, &[]);
    }
}

/// Whether car 1 touches car 0, which it comes to from 20 m behind it.
fn hits(race: &Race, field: &mut Field, orders: &[Order]) -> bool {
    let at = field.runners()[0].progress().metres() - 20.0;
    put(race, field, 1, at, 25.0);
    (0..1_500).any(|_| {
        race.step(field, orders);
        !field.together().touches().is_empty()
    })
}

#[test]
fn off_unless_asked_for() {
    let race = race(3, 1);
    let mut field = standing(&race);
    run(&race, &mut field, 5_100);
    assert!(!race.has_rules() && field.stewards().is_none() && !field.is_see_through(0));
    assert!(hits(&race, &mut field, &wishes(3, &[(0, Wish::Unsteered)])));
}

/// As long as nobody is see-through, the cars drive as without a judge.
#[test]
fn a_judge_that_has_nothing_to_say_changes_nothing() {
    let (off, on) = (race(4, 1), race(4, 1).with_rules());
    let (mut one, mut other) = (off.begin(), on.begin());
    let orders = [Order { input: ControlInput { throttle: 0.4, ..FULL_THROTTLE }, ..Order::NONE }; 4];
    for _ in 0..9_000 {
        off.step(&mut one, &orders);
        on.step(&mut other, &orders);
        assert!((0..4).all(|place| !other.is_see_through(place)));
    }
    assert!(one.states() == other.states() && one.order() == other.order() && one.hash() != other.hash());
}

#[test]
fn a_car_in_the_way_is_driven_through() {
    let race = race(3, 1).with_rules();
    let mut field = standing(&race);
    assert!(hits(&race, &mut field, &[]));
    let mut field = standing(&race);
    run(&race, &mut field, 5_100);
    assert!(field.is_see_through(0) && judge(&field).reasons(0).is_in_the_way && !judge(&field).reasons(0).is_not_driven);
    assert!(!hits(&race, &mut field, &[]) && field.presences[0] == Presence::Apart);
    // It is solid again after it has driven for 1 s, and once there is room.
    put(&race, &mut field, 1, 400.0, 0.0);
    hold(&race, &mut field, 900, &[(0, 20.0)]);
    assert!(field.is_see_through(0));
    hold(&race, &mut field, 200, &[(0, 20.0)]);
    assert!(!field.is_see_through(0) && field.presences[0] == Presence::Full);
}

/// At the lights nobody is in the way, however long they last.
#[test]
fn it_counts_from_the_lights_on() {
    let race = race(2, 1).with_rules();
    let mut field = started(&race);
    run(&race, &mut field, 4_900);
    assert!(!field.is_see_through(0));
    run(&race, &mut field, 200);
    assert!(field.is_see_through(0));
}

#[test]
fn nobody_steers() {
    let race = race(3, 1).with_rules();
    let mut field = standing(&race);
    let unsteered = wishes(3, &[(0, Wish::Unsteered)]);
    // From the first tick on, also if it would be hit in that very one.
    let presence = |field: &mut Field, orders: &[Order]| {
        race.step(field, orders);
        field.presences[0]
    };
    assert!(presence(&mut field, &[]) == Presence::Full && presence(&mut field, &unsteered) == Presence::Apart);
    assert!(field.is_see_through(0) && judge(&field).reasons(0).is_not_driven);
    assert!(!hits(&race, &mut field, &unsteered));
    // Then somebody does again, and there is room.
    put(&race, &mut field, 1, 400.0, 0.0);
    run(&race, &mut field, 3);
    assert!(!field.is_see_through(0));
}

#[test]
fn the_wrong_way() {
    let race = race(3, 1).with_rules();
    let mut field = standing(&race);
    hold(&race, &mut field, 600, &[(0, -10.0)]);
    assert!(judge(&field).is_wrong_way(0) && !field.is_see_through(0));
    hold(&race, &mut field, 1_500, &[(0, -10.0)]);
    assert!(judge(&field).reasons(0).goes_wrong_way && field.is_see_through(0));
}

/// A car that is put back or faults stands in a free place afterwards, and is solid.
#[test]
fn back_on_the_road_it_is_solid() {
    for is_fault in [false, true] {
        let race = race(3, 1).with_rules();
        let mut field = standing(&race);
        run(&race, &mut field, 5_100);
        assert!(field.is_see_through(0));
        if is_fault {
            spoil(&mut field.states[0]);
            race.step(&mut field, &[]);
        } else {
            race.step(&mut field, &wishes(3, &[(0, Wish::PutBack)]));
        }
        run(&race, &mut field, 3);
        assert!(field.runners()[0].is_on_road() && !field.is_see_through(0));
    }
}

/// Who is see-through for two reasons stays so until both are over.
#[test]
fn two_reasons_at_once() {
    let race = race(3, 1).with_rules();
    let mut field = standing(&race);
    for _ in 0..5_100 {
        race.step(&mut field, &wishes(3, &[(0, Wish::Unsteered)]));
    }
    let reasons = judge(&field).reasons(0);
    assert!(reasons.is_not_driven && reasons.is_in_the_way);
    run(&race, &mut field, 10);
    assert!(field.is_see_through(0) && !judge(&field).reasons(0).is_not_driven);
}

/// With contact and without it, where being see-through makes no difference.
#[test]
fn a_yellow_flag() {
    for race in [race(3, 1).with_rules(), race(3, 1).without_contact().with_rules()] {
        let mut field = standing(&race);
        // It gets going, and then stops on the road.
        hold(&race, &mut field, 5_100, &[(0, 7.0)]);
        put(&race, &mut field, 1, 10.0, 0.0);
        let is_yellow = |field: &Field| matches!(judge(field).flag(1), Flag::Yellow { ahead } if ahead > 50.0 && ahead < 100.0);
        assert!(judge(&field).flag(1) == Flag::None);
        hold(&race, &mut field, 600, &[(0, 0.0), (1, 7.0)]);
        assert!(is_yellow(&field) && judge(&field).flag(0) == Flag::None && judge(&field).flag(2) == Flag::None);
        // Until nobody can hit it any more.
        hold(&race, &mut field, 4_500, &[(0, 0.0), (1, 0.0)]);
        assert!(field.is_see_through(0) && judge(&field).flag(1) == Flag::None);
    }
}

/// It is shown to a car that is about to be lapped, also in the tick in which that finishes, and not after it.
#[test]
fn a_blue_flag_until_the_finish() {
    let race = race(3, 1).with_rules();
    let mut field = started(&race);
    put(&race, &mut field, 2, goal(&race) - 5.0, 40.0);
    hold(&race, &mut field, 200, &[(2, 40.0)]);
    assert!(has_finished(&field, 2));
    put(&race, &mut field, 0, race.gates.length - 5.0, 20.0);
    put(&race, &mut field, 1, goal(&race) - 25.0, 20.0);
    let mut flags = Vec::new();
    while !has_finished(&field, 0) {
        hold(&race, &mut field, 1, &[(0, 20.0), (1, 20.0)]);
        flags.push(judge(&field).flag(0));
    }
    assert!(flags.len() > 200 && flags[2..].iter().all(|flag| *flag == Flag::Blue), "{flags:?}");
    hold(&race, &mut field, 1, &[(0, 20.0), (1, 20.0)]);
    assert!(!has_finished(&field, 1) && judge(&field).flag(0) == Flag::None);
}

/// From the first straight across the grass to the end of the bend.
#[test]
fn a_cut_is_ruled_once() {
    let race = race(2, 1).with_rules();
    let mut field = started(&race);
    put(&race, &mut field, 0, 60.0, 60.0);
    hold(&race, &mut field, 20, &[(0, 60.0)]);
    // It is carried, since a wall stands beside this road.
    let (from, to) = (field.states[0].chassis.position, race.track().centre(312.0).position);
    let ticks = ((to - from).length() / 0.12) as u64;
    for tick in 1..=ticks {
        let chassis = &mut field.states[0].chassis;
        chassis.position = from + (to - from) * (tick as f64 / ticks as f64);
        chassis.velocity = (to - from) * (120.0 / (to - from).length());
        race.step(&mut field, &[]);
    }
    hold(&race, &mut field, 3_000, &[(0, 60.0)]);
    let rulings = judge(&field).rulings();
    let is_gain = |kind: &Kind| matches!(kind, Kind::Gain { .. });
    assert!(rulings.len() == 1 && rulings[0].car == 0 && is_gain(&rulings[0].kind), "{rulings:?}");
}

/// Equal orders give equal races, and the hash knows the judge.
#[test]
fn the_hash_has_the_judge() {
    let race = race(3, 1).with_rules();
    let drive = |wish: Wish| {
        let mut field = standing(&race);
        race.step(&mut field, &wishes(3, &[(0, wish)]));
        field
    };
    let (one, same, other) = (drive(Wish::None), drive(Wish::None), drive(Wish::Unsteered));
    assert!(one.hash() == same.hash() && one.hash() != other.hash() && one.states() == other.states());
}

#[test]
fn any_orders_are_fine_with_rules() {
    let race = race(5, 2).with_rules();
    let mut dice = Dice::new(9);
    let mut field = race.begin();
    let mut orders = wishes(5, &[]);
    for tick in 0..40_000 {
        if tick % 50 == 0 {
            for order in &mut orders {
                let numbers = [-1.0, 1.0, 0.5, 0.0, f64::NAN, 1e300];
                let mut number = || numbers[dice.below(6) as usize];
                order.input = ControlInput { steering: number(), throttle: number(), brake: number(), ..order.input };
                order.wish = [Wish::None, Wish::None, Wish::PutBack, Wish::Unsteered, Wish::Away][dice.below(5) as usize];
            }
        }
        if dice.below(2000) == 0 {
            spoil(&mut field.states[dice.below(5) as usize]);
        }
        race.step(&mut field, &orders);
        assert!(field.order().len() == 5);
    }
}
