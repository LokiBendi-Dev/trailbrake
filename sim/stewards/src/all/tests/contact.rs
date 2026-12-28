//! Each condition, just met and just missed.

use super::*;

const HIT: Blow = Blow { cars: [0, 1], speed: 4.0 };

/// Four cars in their second lap. Car 0 is 12 m behind car 1 and comes closer at 4 m/s, for 1.8 s. The others are far
/// away. `change` may alter anything before each tick, whose number it gets.
fn chase(blow: Blow, mut change: impl FnMut(u64, &mut World)) -> World {
    let mut world = World::after(4, 4_500.0);
    world.put(1, 4_600.0);
    world.put(0, 4_588.0);
    // Nobody jumps in a race, so the judge has to forget it.
    world.run(3_000);
    world.put(0, world.cars[1].metres - 12.0);
    world.cars[0].along = 54.0;
    for tick in 0..1_800 {
        change(tick, &mut world);
        world.step(&[]);
    }
    world.step(&[blow]);
    world
}

fn excuse(world: &World) -> Option<Excuse> {
    let contact = world.stewards.contacts()[0];
    assert_eq!((contact.behind, contact.ahead), (0, 1));
    contact.excuse
}

fn after(blow: Blow, change: impl FnMut(u64, &mut World)) -> Option<Excuse> {
    excuse(&chase(blow, change))
}

#[test]
fn a_clear_case_is_ruled_once() {
    let mut world = chase(HIT, |_, _| {});
    assert_eq!(excuse(&world), None);
    assert!(world.stewards.rulings().is_empty());
    // It goes on touching, and that is still the same contact.
    for _ in 0..6_000 {
        world.step(&[Blow { cars: [1, 0], speed: 0.6 }]);
    }
    world.run(2_000);
    let rulings = world.stewards.rulings();
    assert_eq!(rulings.len(), 1);
    assert_eq!((rulings[0].car, rulings[0].kind, rulings[0].number), (0, Kind::Hit { ahead: 1, speed: 4.0 }, 1));
    assert!(world.stewards.contacts().is_empty());
}

#[test]
fn the_order_of_the_cars_in_a_blow_says_nothing() {
    assert_eq!(after(Blow { cars: [1, 0], speed: 4.0 }, |_, _| {}), None);
}

#[test]
fn soft_blows_are_for_nobody() {
    assert_eq!(after(Blow { speed: 3.1, ..HIT }, |_, _| {}), None);
    assert_eq!(after(Blow { speed: 2.9, ..HIT }, |_, _| {}), Some(Excuse::Soft));
    // A car that brakes at 18 m/s^2 is shown wrongly by more.
    let hard = Build { brakes: 18.0, ..BUILD };
    let with = |speed: f64| after(Blow { speed, ..HIT }, move |_, world| world.stewards.builds[1] = hard);
    assert_eq!((with(4.4), with(4.6)), (Some(Excuse::Soft), None));
    // Weak brakes don't make a softer blow a hard one.
    let weak = Build { brakes: 5.0, ..BUILD };
    let both = |_: u64, world: &mut World| (world.stewards.builds[0], world.stewards.builds[1]) = (weak, weak);
    assert_eq!(after(Blow { speed: 2.9, ..HIT }, both), Some(Excuse::Soft));
}

#[test]
fn the_hardest_blow_counts() {
    let mut world = chase(Blow { speed: 1.0, ..HIT }, |_, _| {});
    assert_eq!(excuse(&world), Some(Excuse::Soft));
    world.run(100);
    world.step(&[HIT]);
    assert_eq!(excuse(&world), None);
    world.run(100);
    world.step(&[Blow { speed: 2.0, ..HIT }]);
    assert_eq!(excuse(&world), None);
    world.run(1_000);
    assert_eq!(world.stewards.rulings().len(), 1);
}

#[test]
fn beside_each_other_is_racing() {
    let across = |offset: f64| after(HIT, move |_, world| world.cars[0].offset = offset);
    assert_eq!((across(1.4), across(1.6)), (None, Some(Excuse::Beside)));
    let shorter = |metres: f64| after(HIT, move |tick, world| if tick == 1_799 { world.put(0, world.cars[1].metres - metres) });
    assert_eq!((shorter(3.3), shorter(3.0)), (None, Some(Excuse::Beside)));
}

#[test]
fn were_beside_each_other_a_moment_ago() {
    let beside = |until: u64| {
        after(HIT, move |tick, world| match tick {
            tick if tick < until => world.put(0, world.cars[1].metres - 1.0),
            tick if tick == until => world.put(0, world.cars[1].metres - 11.0),
            _ => {}
        })
    };
    assert_eq!(beside(100), Some(Excuse::WereBeside));
}

#[test]
fn the_car_ahead_moved_over() {
    let from = |offset: f64| after(HIT, move |tick, world| world.cars[1].offset = if tick < 900 { offset } else { 0.0 });
    assert_eq!((from(2.5), from(-2.5)), (Some(Excuse::MovedOver), Some(Excuse::MovedOver)));
    // From less far beside, or as both follow the road.
    assert_eq!(from(1.6), None);
    let both = after(HIT, |tick, world| {
        let offset = tick as f64 * 0.002;
        (world.cars[0].offset, world.cars[1].offset) = (offset, offset);
    });
    assert_eq!(both, None);
}

#[test]
fn a_car_in_trouble_may_be_hit() {
    let with = |at: u64, change: fn(&mut Seen, bool)| after(HIT, move |tick, world| change(&mut world.cars[1], tick == at));
    assert_eq!(with(1_000, |car, is_now| car.is_off = is_now), Some(Excuse::InTrouble));
    assert_eq!(with(1_000, |car, is_now| car.is_at_wall = is_now), Some(Excuse::InTrouble));
    assert_eq!(with(1_000, |car, _| car.slide = 0.25), Some(Excuse::InTrouble));
    assert_eq!(with(1_000, |car, _| car.slide = 0.15), None);
    assert_eq!(with(1_000, |car, is_now| car.epoch += is_now as u64), Some(Excuse::InTrouble));
}

#[test]
fn braking_for_nothing_is_no_ones_fault_behind() {
    let slower = |along: f64, from: u64, to: u64| {
        after(HIT, move |tick, world| {
            world.cars[1].along = if tick >= from && tick < to { along } else { SPEED };
            world.put(0, world.cars[1].metres - 6.0);
        })
    };
    // Hard until the blow, just enough, and by nearly nothing.
    assert_eq!(slower(40.0, 1_000, 9_999), Some(Excuse::Slowed));
    assert_eq!(slower(48.8, 1_500, 9_999), Some(Excuse::Slowed));
    assert_eq!(slower(49.2, 1_500, 9_999), None);
    // It braked 3 s ago, and goes on as slowly. Or it is as quick as before again.
    assert_eq!(slower(48.0, 0, 9_999), Some(Excuse::Slowed));
    assert_eq!(slower(48.0, 0, 1_700), None);
    // It is just slow all the time: then whoever comes too fast is to blame.
    let slow_for = |along: f64, ticks: u64| {
        let mut world = World::after(4, 4_600.0);
        world.cars[1].along = along;
        world.run(ticks);
        world.put(0, world.cars[1].metres - 12.0);
        world.cars[0].along = along + 5.0;
        world.run(1_500);
        world.step(&[HIT]);
        excuse(&world)
    };
    let slow = |along: f64| slow_for(along, 5_000);
    assert_eq!((slow(40.5), slow(39.5)), (None, Some(Excuse::Slowed)));
    // It became slower 3.5 s ago.
    assert_eq!(slow_for(48.0, 2_000), Some(Excuse::Slowed));
    // It was quicker than usual, and isn't any more.
    let quicker = after(HIT, |tick, world| world.cars[1].along = if tick < 800 { 53.0 } else { SPEED });
    assert_eq!(quicker, None);
}

/// The judge counts only what the car ahead loses below its speed of a lap earlier. If it was quicker than that before it
/// braked, whoever is behind gets no excuse. The shares are those of `Dabs 9018` of `races judge` with the touring car on
/// the Rabenkamm. That is an open question of docs/RACE-RULES.md, and has to be answered before anybody is told of a hit.
/// `quicker` above is its other side: whoever only loses a tow hasn't braked for nothing.
#[test]
fn whoever_was_slower_a_lap_earlier_can_brake_for_nothing() {
    let brakes = |before: f64| {
        after(HIT, move |tick, world| {
            let share = match tick {
                0..100 => before,
                100..580 => before - 0.0473 * (tick - 100) as f64 / 480.0,
                _ => before - 0.03,
            };
            world.cars[1].along = share * SPEED;
            world.put(0, world.cars[1].metres - 6.0);
        })
    };
    assert_eq!((brakes(1.0), brakes(1.0485)), (Some(Excuse::Slowed), None));
}

#[test]
fn a_small_habit_is_no_trick() {
    // It is slower than others at one place, in one lap and in the next one.
    let twice = |then: f64, now: f64| {
        let mut world = World::after(4, 4_600.0);
        for along in [then, now] {
            world.cars[1].along = SPEED;
            world.run(5_000);
            while !(world.cars[1].distance > 1_500.0 && world.cars[1].distance < 1_600.0) {
                world.step(&[]);
            }
            world.cars[1].along = along;
            world.put(0, world.cars[1].metres - 12.0);
            world.cars[0].along = along + 4.0;
            world.run(1_800);
        }
        world.step(&[HIT]);
        excuse(&world)
    };
    assert_eq!(twice(48.0, 48.0), None);
    assert_eq!(twice(SPEED, 48.0), Some(Excuse::Slowed));
    // By more, it did the same trick twice.
    assert_eq!(twice(45.0, 45.0), Some(Excuse::Slowed));
}

#[test]
fn a_third_car_pushed() {
    for car in [0, 1] {
        let pushed = |at: u64| {
            let mut world = chase(HIT, |_, _| {});
            // The same once more, with a push before it.
            world.run(4_000);
            world.put(0, world.cars[1].metres - 12.0);
            for tick in 0..1_800 {
                let push = [Blow { cars: [car, 2], speed: 1.0 }];
                world.step(if tick == at { &push } else { &[] });
            }
            world.step(&[HIT]);
            let contact = world.stewards.contacts().iter().find(|contact| contact.behind == 0 && contact.ahead == 1);
            contact.unwrap().excuse
        };
        assert_eq!((pushed(1_000), pushed(100)), (Some(Excuse::Pushed), None));
    }
    // In the same tick, too.
    let mut world = chase(HIT, |_, _| {});
    world.run(4_000);
    world.put(0, world.cars[1].metres - 12.0);
    world.run(1_800);
    world.step(&[HIT, Blow { cars: [3, 0], speed: 1.0 }]);
    assert_eq!(world.stewards.contacts()[0].excuse, Some(Excuse::Pushed));
}

#[test]
fn only_while_both_race_and_are_driven() {
    assert_eq!(after(HIT, |_, world| world.cars[1].is_racing = false), Some(Excuse::NotRacing));
    assert_eq!(after(HIT, |_, world| world.cars[0].is_driven = false), Some(Excuse::NotDriven));
    // The tick of the finish still counts, since it raced before it.
    assert_eq!(after(HIT, |_, _| {}), None);
    // 8 s after the lights, it isn't the start any more, but nobody has driven there yet.
    let mut world = World::new(2);
    world.put(0, -112.0);
    world.run(2_000);
    world.step(&[HIT]);
    assert_eq!(world.stewards.contacts()[0].excuse, Some(Excuse::NotRacing));
}

#[test]
fn nobody_knows_what_is_usual_in_the_first_lap() {
    let mut world = World::new(2);
    world.put(0, -140.0);
    world.cars[0].along = 53.0;
    world.run(11_800);
    world.step(&[HIT]);
    assert_eq!(excuse(&world), Some(Excuse::Unknown));
}

#[test]
fn two_alone_have_no_judge() {
    // The car ahead could brake for nothing at the same place in each lap, and nobody would know.
    let mut world = World::after(2, 4_600.0);
    world.put(0, world.cars[1].metres - 12.0);
    world.run(5_000);
    world.step(&[HIT]);
    assert_eq!(excuse(&world), Some(Excuse::Unknown));
}

/// Car 0 follows car 1 for 6 s and then hits it. `change` happens so many ticks before, for one look.
fn before(ago: u64, change: impl Fn(&mut World, bool)) -> Option<Excuse> {
    let mut world = World::after(4, 4_600.0);
    world.put(0, world.cars[1].metres - 12.0);
    world.run(6_000 - ago);
    change(&mut world, true);
    world.run(40);
    change(&mut world, false);
    world.run(ago - 40);
    world.step(&[HIT]);
    excuse(&world)
}

#[test]
fn each_time_limit_from_both_sides() {
    let limit = |excuse: Excuse, ticks: u64, change: &dyn Fn(&mut World, bool)| {
        assert_eq!((before(ticks - 100, change), before(ticks + 100, change)), (Some(excuse), None));
    };
    limit(Excuse::InTrouble, 3_000, &|world, is_now| world.cars[1].is_off = is_now);
    limit(Excuse::InTrouble, 3_000, &|world, is_now| world.cars[1].is_at_wall = is_now);
    for car in [0, 1] {
        limit(Excuse::InTrouble, 3_000, &|world, is_now| world.cars[car].epoch += is_now as u64);
        limit(Excuse::Yellow, 3_000, &|world, is_now| if is_now { world.stewards.known[car].saw_yellow = world.time });
        limit(Excuse::Pushed, 1_500, &|world, is_now| {
            if is_now {
                world.step(&[Blow { cars: [car, 2], speed: 1.0 }]);
            }
        });
    }
    limit(Excuse::WereBeside, 2_000, &|world, is_now| world.put(0, world.cars[1].metres - if is_now { 1.0 } else { 12.0 }));
    limit(Excuse::MovedOver, 2_000, &|world, is_now| world.cars[1].offset = if is_now { 2.5 } else { 0.0 });
}

#[test]
fn both_have_to_race_and_be_driven() {
    for car in [0, 1] {
        assert_eq!(after(HIT, |_, world| world.cars[car].is_racing = false), Some(Excuse::NotRacing));
        assert_eq!(after(HIT, |_, world| world.cars[car].is_driven = false), Some(Excuse::NotDriven));
        // It finished one tick ago.
        let mut world = chase(HIT, |_, _| {});
        world.run(2_000);
        world.put(0, world.cars[1].metres - 12.0);
        world.run(3_000);
        world.cars[car].is_racing = false;
        world.step(&[HIT]);
        assert_eq!(excuse(&world), Some(Excuse::NotRacing));
    }
}

#[test]
fn not_in_the_first_8_s() {
    let start = |ticks: u64| {
        let mut world = World::new(2);
        world.put(0, -112.0);
        world.run(ticks);
        world.step(&[HIT]);
        excuse(&world)
    };
    assert_eq!((start(7_900), start(8_100)), (Some(Excuse::NotRacing), Some(Excuse::Unknown)));
}

#[test]
fn a_car_that_creeps_is_in_trouble() {
    let slow = |along: f64| after(HIT, move |tick, world| if tick == 1_790 { world.cars[1].along = along });
    assert_eq!((slow(4.9), slow(5.1)), (Some(Excuse::InTrouble), Some(Excuse::Slowed)));
}

#[test]
fn it_is_ruled_after_3_s_at_last() {
    let mut world = chase(HIT, |_, _| {});
    let mut touch = |ticks: u64| {
        for _ in 0..ticks {
            world.step(&[Blow { cars: [0, 1], speed: 0.6 }]);
        }
        world.stewards.rulings().len()
    };
    assert_eq!((touch(2_900), touch(200), touch(4_000)), (0, 1, 1));
}

#[test]
fn a_light_touch_hides_no_hard_hit_after_it() {
    let mut world = chase(HIT, |_, _| {});
    world.run(4_000);
    world.put(0, world.cars[1].metres - 12.0);
    world.cars[0].along = SPEED;
    world.run(3_000);
    let before = world.stewards.rulings().len();
    for _ in 0..3_500 {
        world.step(&[Blow { cars: [0, 1], speed: 0.6 }]);
    }
    world.step(&[Blow { cars: [0, 1], speed: 9.0 }]);
    world.run(2_000);
    assert_eq!(world.stewards.rulings().len(), before + 1);
}

#[test]
fn braking_for_a_yellow_flag() {
    let excuse = after(HIT, |_, world| {
        let place = world.cars[1].metres + 150.0;
        world.put(3, place);
        world.cars[3].along = 0.0;
    });
    assert_eq!(excuse, Some(Excuse::Yellow));
}
