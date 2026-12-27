use super::*;

fn flag(world: &World) -> Flag {
    world.stewards.flag(1)
}

/// Car 0 is a lap ahead, so many m behind car 1 on the road and 10 m/s quicker.
fn lapping(behind: f64) -> World {
    let mut world = World::after(3, 1_000.0);
    world.put(1, 4_000.0);
    world.put(0, 7_000.0 - behind);
    world.put(2, 5_500.0);
    world.cars[1].along = 40.0;
    world
}

#[test]
fn blue_from_near_until_past() {
    let mut world = lapping(80.0);
    world.step(&[]);
    assert_eq!(flag(&world), Flag::None);
    world.run(600);
    assert_eq!(flag(&world), Flag::Blue);
    assert_eq!(world.stewards.flag(0), Flag::None);
    // It falls back, but not far.
    world.cars[0].along = 38.0;
    world.run(3_000);
    assert_eq!(flag(&world), Flag::Blue);
    world.cars[0].along = 25.0;
    world.run(4_000);
    assert_eq!(flag(&world), Flag::None);
    world.cars[0].along = 60.0;
    world.run(3_500);
    assert_eq!(flag(&world), Flag::Blue);
    world.run(4_500);
    assert_eq!(flag(&world), Flag::None);
}

#[test]
fn no_blue_for_a_place_or_a_see_through_car() {
    let mut world = World::after(2, 1_000.0);
    world.put(0, world.cars[1].metres - 20.0);
    world.run(10);
    assert_eq!(flag(&world), Flag::None);
    let mut world = lapping(50.0);
    world.cars[0].is_driven = false;
    world.run(10);
    assert_eq!(flag(&world), Flag::None);
    world.cars[0].is_driven = true;
    world.run(1_100);
    assert_eq!(flag(&world), Flag::Blue);
    world.cars[0].is_racing = false;
    world.step(&[]);
    assert_eq!(flag(&world), Flag::None);
}

#[test]
fn yellow_before_a_car_that_stands() {
    let mut world = World::after(2, 1_200.0);
    world.put(1, 1_000.0);
    world.cars[0].along = 0.0;
    world.run(450);
    assert_eq!(flag(&world), Flag::None);
    world.run(100);
    assert!(matches!(flag(&world), Flag::Yellow { ahead } if ahead > 150.0 && ahead < 200.0));
    assert_eq!(world.stewards.flag(0), Flag::None);
    // It drives again, and that has to last.
    world.cars[0].along = 30.0;
    world.run(900);
    assert!(matches!(flag(&world), Flag::Yellow { .. }));
    world.run(200);
    assert_eq!(flag(&world), Flag::None);
}

#[test]
fn yellow_ends_when_the_car_is_see_through_or_gone() {
    for case in 0..3 {
        let mut world = World::after(2, 1_200.0);
        world.put(0, 1_600.0);
        world.cars[0].along = 0.0;
        world.run(1_000);
        world.put(1, 1_400.0);
        world.step(&[]);
        assert!(matches!(flag(&world), Flag::Yellow { .. }));
        match case {
            0 => world.cars[0].is_there = false,
            1 => world.put_back(0, 1_550.0),
            _ => {
                world.cars[1].along = 20.0;
                world.run(4_100);
            }
        }
        world.step(&[]);
        assert_eq!(flag(&world), Flag::None);
    }
}

#[test]
fn no_yellow_far_away_or_just_after_the_start() {
    let mut world = World::after(2, 1_200.0);
    world.put(0, 1_800.0);
    world.cars[0].along = 0.0;
    world.put(1, 1_400.0);
    world.run(1_000);
    assert_eq!(flag(&world), Flag::None);
    let mut world = World::new(2);
    world.cars[0].along = 0.0;
    world.run(1_000);
    assert_eq!(flag(&world), Flag::None);
}

#[test]
fn yellow_from_20_s_after_the_start_and_5_s_after_being_put_back() {
    let shows = |run: u64| {
        let mut world = World::new(2);
        world.run(run - 2_000);
        world.cars[0].along = 0.0;
        world.put(1, world.cars[0].metres - 100.0);
        world.cars[1].along = 0.0;
        world.run(2_000);
        matches!(flag(&world), Flag::Yellow { .. })
    };
    assert_eq!((shows(19_900), shows(20_100)), (false, true));
    // It gets going again.
    let mut world = World::after(3, 1_500.0);
    world.put_back(0, 1_500.0);
    for tick in 0..8_000 {
        world.cars[0].along = (tick as f64 * 0.007).min(SPEED);
        world.put(1, world.cars[0].metres - 150.0);
        world.step(&[]);
        assert_eq!(flag(&world), Flag::None);
    }
}

#[test]
fn yellow_before_blue() {
    let mut world = lapping(50.0);
    world.put(2, 7_150.0);
    world.cars[2].along = 0.0;
    world.run(600);
    assert!(matches!(flag(&world), Flag::Yellow { .. }));
}
