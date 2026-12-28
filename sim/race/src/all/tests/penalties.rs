//! Seconds for time gained off the road, and what they do to the results.

use super::rules::{carry, cut, hold, judge};
use super::*;

fn penalties(field: &Field) -> Vec<u32> {
    field.runners().iter().map(|runner| runner.penalty()).collect()
}

/// Twice the gain, rounded up, but at most 5 s more than it.
#[test]
fn what_a_gain_costs() {
    let costs = [(0.5, 1), (0.6, 2), (1.0, 2), (1.04, 2), (1.06, 3), (1.2, 3), (4.9, 10), (5.0, 10), (5.1, 11), (7.3, 13), (30.0, 35)];
    for (gain, seconds) in costs {
        assert!(penalty_for(gain) == seconds, "{gain}: {}", penalty_for(gain));
    }
    assert!(penalty_for(f64::NAN) == 0 && penalty_for(-3.0) == 0 && penalty_for(1e300) == 100_005);
}

/// Each time off costs its own seconds, once. Only the result has them: with warnings alone the race is the same.
#[test]
fn each_cut_costs_seconds_only_with_penalties() {
    let drive = |race: Race| {
        let mut field = started(&race);
        cut(&race, &mut field, 0.0, &[0]);
        let first = penalties(&field)[0];
        let before = field.hash();
        cut(&race, &mut field, race.gates.length, &[0]);
        (field, first, before)
    };
    let (warned, none, without) = drive(race(2, 1).with_rules());
    let (field, first, with) = drive(race(2, 1).with_penalties());
    let costs: Vec<u32> = judge(&field).rulings().iter().map(|ruling| match ruling.kind {
        Kind::Gain { seconds } => penalty_for(seconds),
        _ => 0,
    }).collect();
    assert!(costs.len() == 2 && costs[0] > 0 && first == costs[0] && penalties(&field) == [costs[0] + costs[1], 0], "{costs:?}");
    assert!(none == 0 && penalties(&warned) == [0, 0] && judge(&warned).rulings() == judge(&field).rulings());
    assert!(warned.states() == field.states() && warned.order() == field.order() && without != with);
}

/// Still within the 100 m after the grass, the first one home gets its seconds in the tick after its finish. Then the
/// second one, 1 s behind, is ahead by the clock.
#[test]
fn a_time_off_that_is_open_at_the_line_still_costs() {
    let race = race(2, 2).with_penalties();
    let mut field = started(&race);
    let goal = goal(&race);
    carry(&race, &mut field, goal - 290.0, race.gates.length - 25.0, &[0]);
    put(&race, &mut field, 1, goal - 85.0, 60.0);
    let both = [(0, 60.0), (1, 60.0)];
    while !has_finished(&field, 0) {
        hold(&race, &mut field, 1, &both);
    }
    assert!(penalties(&field) == [0, 0] && !field.can_be_passed(0));
    hold(&race, &mut field, 1, &both);
    assert!(penalties(&field)[0] >= 2 && field.order() == [0, 1] && field.can_be_passed(0), "{:?}", penalties(&field));
    while !has_finished(&field, 1) {
        hold(&race, &mut field, 1, &both);
    }
    assert!(field.order() == [1, 0] && !field.can_be_passed(0));
    let before = penalties(&field);
    hold(&race, &mut field, 2_000, &both);
    assert!(penalties(&field) == before);
}

/// Laps come first, then the time with the seconds. If that is equal, whoever was home first is ahead.
#[test]
fn results_go_by_laps_and_then_by_both_together() {
    let race = race(4, 4);
    let mut field = started(&race);
    let mut order = |cars: [(u64, u32, u32); 4]| {
        for (runner, (ticks, laps, penalty)) in field.runners.iter_mut().zip(cars) {
            runner.fate = Fate::Finished(Finish { ticks, past: 0.0, laps });
            runner.penalty = penalty;
        }
        field.sort();
        field.order().to_vec()
    };
    assert!(order([(90_000, 2, 0), (91_000, 2, 0), (92_999, 2, 0), (89_000, 1, 0)]) == [0, 1, 2, 3]);
    // Behind both, but never behind a car that it has lapped.
    assert!(order([(90_000, 2, 3), (91_000, 2, 0), (92_999, 2, 0), (89_000, 1, 0)]) == [1, 2, 0, 3]);
    assert!(order([(90_000, 2, 300), (91_000, 2, 0), (92_999, 2, 0), (89_000, 1, 0)]) == [1, 2, 0, 3]);
    assert!(order([(92_000, 2, 0), (90_000, 2, 2), (91_000, 2, 1), (89_000, 1, 0)]) == [1, 2, 0, 3]);
}

/// The first one is home with 3 s. The second one is still on the way in the same lap, and the third one a lap behind.
#[test]
fn a_place_can_change_until_nobody_is_soon_enough() {
    let race = race(3, 3);
    let mut field = started(&race);
    put(&race, &mut field, 1, goal(&race) - 300.0, 0.0);
    put(&race, &mut field, 2, 100.0, 0.0);
    field.runners[0].fate = Fate::Finished(Finish { ticks: field.time(), past: 0.0, laps: 2 });
    assert!(!field.can_be_passed(0));
    field.runners[0].penalty = 3;
    assert!(field.can_be_passed(0) && !field.can_be_passed(1) && !field.can_be_passed(7));
    // Its own seconds count too.
    field.runners[1].penalty = 3;
    assert!(!field.can_be_passed(0));
    field.runners[1].penalty = 1;
    assert!(field.can_be_passed(0));
    // It would have to finish in tick 1,999 at the latest.
    field.lights_out -= 1_998;
    assert!(field.time() == 1_998 && field.can_be_passed(0));
    field.lights_out -= 1;
    assert!(!field.can_be_passed(0));
    field.runners[1].penalty = 0;
    assert!(field.can_be_passed(0));
    field.phase = Phase::Ended;
    assert!(!field.can_be_passed(0));
    field.phase = Phase::Over;
    field.runners[1].fate = Fate::Out;
    assert!(!field.can_be_passed(0));
}
