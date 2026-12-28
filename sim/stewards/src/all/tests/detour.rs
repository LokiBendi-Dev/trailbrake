use super::*;

/// Car 0 leaves the road in its third lap for 2 s, and drives as fast meanwhile and afterwards. `cars` have done their laps
/// at 50 m/s.
fn leave(speed: f64, change: impl Fn(u64, &mut World)) -> World {
    let mut world = World::after(2, 7_000.0);
    world.run(4_000);
    for tick in 0..8_000 {
        world.cars[0].is_off = tick < 2_000;
        world.cars[0].along = if tick < 4_000 { speed } else { SPEED };
        change(tick, &mut world);
        world.step(&[]);
    }
    world
}

fn gains(world: &World) -> Vec<f64> {
    let gain = |ruling: &Ruling| match ruling.kind {
        Kind::Gain { seconds } if ruling.car == 0 => Some(seconds),
        _ => None,
    };
    world.stewards.rulings().iter().filter_map(gain).collect()
}

#[test]
fn quicker_off_the_road_is_a_gain() {
    // 2 s off, and 1.6 s more until 100 m after it.
    let found = gains(&leave(60.0, |_, _| {}));
    assert!(found.len() == 1 && (found[0] - 0.73).abs() < 0.05);
    let quick = leave(53.0, |_, _| {});
    assert!(gains(&quick).is_empty() && quick.stewards.account(0).is_some_and(|account| !account.is_excused));
    let slower = leave(40.0, |_, _| {});
    assert!(gains(&slower).is_empty() && slower.stewards.last_detour(0).is_some_and(|gained| gained < -0.5));
}

#[test]
fn quicker_on_the_road_is_none() {
    assert!(gains(&leave(60.0, |_, world| world.cars[0].is_off = false)).is_empty());
}

#[test]
fn off_twice_is_one_stretch() {
    let world = leave(60.0, |tick, world| world.cars[0].is_off = tick < 1_000 || (1_500..2_000).contains(&tick));
    assert_eq!(gains(&world).len(), 1);
}

#[test]
fn whoever_was_hit_or_warned_is_excused() {
    let mut world = World::after(2, 7_000.0);
    world.step(&[Blow { cars: [0, 1], speed: 1.0 }]);
    world.cars[0].along = 60.0;
    for tick in 0..8_000 {
        world.cars[0].is_off = (1_000..3_000).contains(&tick);
        world.step(&[]);
    }
    let is_excused = |world: &World| world.stewards.account(0).is_some_and(|account| account.is_excused && account.measure.is_none());
    assert!(gains(&world).is_empty() && is_excused(&world));
    let warned = leave(60.0, |tick, world| {
        world.cars[0].is_off = (1_000..3_000).contains(&tick);
        world.put(1, world.cars[0].metres + 100.0);
        world.cars[1].along = 0.0;
    });
    assert!(gains(&warned).is_empty() && is_excused(&warned));
}

#[test]
fn a_touch_on_the_way_excuses_nothing() {
    let mut world = World::after(2, 7_000.0);
    world.run(4_000);
    world.cars[0].along = 60.0;
    for tick in 0..8_000 {
        world.cars[0].is_off = tick < 3_000;
        world.step(if tick == 2_900 { &[Blow { cars: [0, 1], speed: 0.6 }] } else { &[] });
    }
    assert_eq!(gains(&world).len(), 1);
}

#[test]
fn the_first_kilometre_says_nothing() {
    // In the second lap at a place that each has driven once, in the first km after the start or behind it.
    let at = |metres: f64| {
        let mut world = World::after(2, LENGTH + metres);
        world.cars[0].along = 70.0;
        for tick in 0..6_000 {
            world.cars[0].is_off = tick < 2_000;
            world.step(&[]);
        }
        gains(&world).len()
    };
    assert_eq!((at(300.0), at(1_300.0)), (0, 1));
}

#[test]
fn being_put_back() {
    // Off the road, it stands again where it left it. Back on it, it keeps what it gained.
    let put_back = |at: u64| {
        let world = leave(60.0, move |tick, world| {
            world.cars[0].is_off &= tick < at;
            if tick == at {
                world.put_back(0, world.cars[0].metres - 1.0);
            }
        });
        gains(&world).len()
    };
    assert_eq!((put_back(1_900), put_back(2_800)), (0, 1));
}

#[test]
fn over_the_line_off_the_road() {
    let world = leave(70.0, |tick, world| {
        world.cars[0].is_off = tick < 2_500;
        world.cars[0].is_racing = tick < 1_800;
    });
    assert_eq!(gains(&world).len(), 1);
}

#[test]
fn without_a_clean_time_only_a_jump_counts() {
    let mut world = World::after(2, 1_500.0);
    for tick in 0..8_000 {
        world.cars[0].is_off = tick < 2_000;
        world.cars[0].along = if tick < 4_000 { 70.0 } else { SPEED };
        world.step(&[]);
    }
    assert!(gains(&world).is_empty());
    for tick in 0..8_000 {
        world.cars[0].is_off = tick < 2_000;
        if tick == 1_000 {
            world.put(0, world.cars[0].metres + 600.0);
        }
        world.step(&[]);
    }
    // 800 m at 100 m/s, and it took 4 s.
    let found = gains(&world);
    assert!(found.len() == 1 && (found[0] - 4.0).abs() < 0.05);
}

/// What the driver of car 0 could be told after each change, with the tick of `leave` in which it came.
fn told(speed: f64, change: impl Fn(u64, &mut World)) -> Vec<(u64, Outing)> {
    let mut world = World::after(2, 7_000.0);
    world.run(4_000);
    let start = world.time;
    let mut told = vec![(0, Outing::None)];
    for tick in 0..8_000 {
        world.cars[0].is_off = tick < 2_000;
        world.cars[0].along = if tick < 4_000 { speed } else { SPEED };
        change(tick, &mut world);
        world.step(&[]);
        let outing = match world.stewards.outing(0) {
            Outing::Back { since } => Outing::Back { since: since - start - 1 },
            Outing::Cleared { at } => Outing::Cleared { at: at - start - 1 },
            other => other,
        };
        if told[told.len() - 1].1 != outing {
            told.push((tick, outing));
        }
    }
    told.remove(0);
    told
}

const OFF: (u64, Outing) = (299, Outing::Off);
const BACK: (u64, Outing) = (2_000, Outing::Back { since: 2_000 });

#[test]
fn being_off_is_told_until_it_was_nothing() {
    // It is slower, and the 100 m take 2.4 s.
    let told = told(40.0, |_, _| {});
    assert!(told[..2] == [OFF, BACK] && told.len() == 3, "{told:?}");
    assert!(matches!(told[2], (tick, Outing::Cleared { at }) if tick == at && (4_399..4_402).contains(&at)), "{told:?}");
}

#[test]
fn a_ruling_says_enough() {
    let told = told(60.0, |_, _| {});
    assert!(told[..2] == [OFF, BACK] && told.len() == 3 && told[2].1 == Outing::None, "{told:?}");
}

#[test]
fn a_short_time_off_is_nothing() {
    let after = |ticks: u64| told(SPEED, move |tick, world| world.cars[0].is_off = tick < ticks || (1_000..1_000 + ticks).contains(&tick));
    assert!(after(299).is_empty());
    // Within the 100 m it is the same time off, so it is told at once.
    let twice = after(300);
    let expected = [OFF, (300, Outing::Back { since: 300 }), (1_000, Outing::Off), (1_300, Outing::Back { since: 1_300 })];
    assert!(twice[..4] == expected && twice.len() == 5 && matches!(twice[4].1, Outing::Cleared { .. }), "{twice:?}");
}

/// Hit just before, nothing to compare with, put back, or over the finish. An older time off that was nothing says nothing
/// about this one.
#[test]
fn what_is_not_judged_ends_in_silence() {
    let again = |tick: u64, world: &mut World| world.cars[0].is_off = tick < 400 || (5_000..5_400).contains(&tick);
    // Still off the road, and just back on it.
    let put_back = |at: u64| told(SPEED, move |tick, world| {
        again(tick, world);
        world.cars[0].is_off &= tick < at;
        if tick == at {
            world.put_back(0, world.cars[0].metres - 1.0);
        }
    });
    let endings = [
        told(SPEED, move |tick, world| {
            again(tick, world);
            // A flag for the car that stands ahead.
            if (4_000..5_400).contains(&tick) {
                world.put(1, world.cars[0].metres + 100.0);
                world.cars[1].along = 0.0;
            }
        }),
        put_back(5_350),
        put_back(5_450),
        told(SPEED, move |tick, world| {
            again(tick, world);
            world.cars[0].is_racing = tick < 5_450;
        }),
    ];
    for told in endings {
        assert!(matches!(told[2].1, Outing::Cleared { .. }) && told[told.len() - 1].1 == Outing::None, "{told:?}");
    }
    let mut world = World::after(2, 1_500.0);
    for tick in 0..8_000 {
        world.cars[0].is_off = tick < 2_000;
        world.step(&[]);
        assert!(!matches!(world.stewards.outing(0), Outing::Cleared { .. }));
    }
    assert!(world.stewards.outing(0) == Outing::None);
}

/// Two judges who differ only in what they would tell: a tick back on the road makes no other difference.
#[test]
fn the_hash_has_what_is_told() {
    let hashes = |off: u64, is_short: bool| {
        let mut world = World::after(2, 7_000.0);
        let mut hashes = Vec::new();
        for tick in 0..4_000 {
            world.cars[0].is_off = tick < off && !(is_short && tick == 100);
            world.step(&[]);
            hashes.push(world.stewards.hash());
        }
        hashes
    };
    // Off for long enough or not, and then cleared or not.
    let (long, short) = (hashes(350, false), hashes(350, true));
    assert!(long[99] == short[99] && long[360] != short[360] && long[3_999] != short[3_999]);
    // Both for long enough, but not since the same tick.
    let (long, short) = (hashes(1_000, false), hashes(1_000, true));
    assert!(long[900] != short[900] && long[1_010] == short[1_010] && long[3_999] == short[3_999]);
}
