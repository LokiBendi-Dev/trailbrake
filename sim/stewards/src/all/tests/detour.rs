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
    assert!(gains(&leave(53.0, |_, _| {})).is_empty());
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
    assert!(gains(&world).is_empty());
    let warned = leave(60.0, |tick, world| {
        world.cars[0].is_off = (1_000..3_000).contains(&tick);
        world.put(1, world.cars[0].metres + 100.0);
        world.cars[1].along = 0.0;
    });
    assert!(gains(&warned).is_empty());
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
    assert_eq!((put_back(1_900), put_back(2_200)), (0, 1));
}

#[test]
fn over_the_line_off_the_road() {
    let world = leave(65.0, |tick, world| {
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
