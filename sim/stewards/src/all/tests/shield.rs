use super::*;

fn is_see_through(world: &World) -> bool {
    world.stewards.is_see_through(0)
}

#[test]
fn the_wrong_way() {
    let mut world = World::new(2);
    world.run(10_000);
    world.cars[0].along = -10.0;
    world.run(400);
    assert!(!world.stewards.is_wrong_way(0));
    world.run(200);
    assert!(world.stewards.is_wrong_way(0) && !is_see_through(&world));
    world.run(1_500);
    assert!(is_see_through(&world) && world.stewards.reasons(0).goes_wrong_way);
    // It stops, and then turns round.
    world.cars[0].along = 0.0;
    world.run(100);
    assert!(is_see_through(&world));
    world.cars[0].along = 20.0;
    world.run(10);
    assert!(!is_see_through(&world) && !world.stewards.is_wrong_way(0));
}

#[test]
fn in_the_way() {
    let mut world = World::new(2);
    world.cars[0].along = 1.0;
    // From the lights on, and not from when it began to stand.
    world.run(4_900);
    assert!(!is_see_through(&world));
    world.run(200);
    assert!(is_see_through(&world) && world.stewards.reasons(0).is_in_the_way);
    // Not by going quicker for a moment.
    world.cars[0].along = 6.0;
    world.run(900);
    assert!(is_see_through(&world));
    world.run(110);
    assert!(!is_see_through(&world));
    // Where others drive at 50 m/s, 6 m/s are too slow.
    let mut world = World::after(3, 4_500.0);
    world.cars[0].along = 17.0;
    world.run(5_100);
    assert!(is_see_through(&world));
    world.cars[0].along = 18.0;
    // Nobody comes from behind.
    for car in 1..3 {
        world.put(car, world.cars[0].metres + 400.0 * car as f64);
    }
    world.run(1_010);
    assert!(!is_see_through(&world));
}

#[test]
fn nobody_can_creep_on_for_good() {
    let mut world = World::after(3, 1_500.0);
    let mut yellow = 0;
    for tick in 0..30_000 {
        world.cars[0].along = if tick % 4_900 < 4_800 { 1.0 } else { 30.0 };
        world.put(1, world.cars[0].metres - 100.0);
        world.step(&[]);
        yellow += matches!(world.stewards.flag(1), Flag::Yellow { .. }) as u32;
    }
    assert!(is_see_through(&world) && yellow > 4_000 && yellow < 5_000);
}

#[test]
fn hits_count_only_if_asked_for() {
    let after_two = |is_asked: bool| {
        let mut world = World::new(4);
        world.stewards = Stewards::new(LENGTH, &[BUILD; 4], None);
        if is_asked {
            world.stewards = world.stewards.with_hits();
        }
        world.run(94_000);
        world.put(0, world.cars[1].metres - 12.0);
        for _ in 0..2 {
            world.run(4_000);
            world.step(&[Blow { cars: [0, 1], speed: 4.0 }]);
            assert_eq!(world.stewards.contacts()[0].excuse, None);
        }
        world.run(1_100);
        (world.stewards.rulings().len(), is_see_through(&world))
    };
    assert_eq!((after_two(false), after_two(true)), ((0, false), (2, true)));
}

#[test]
fn being_put_back_ends_it() {
    let mut world = World::new(2);
    world.run(1_000);
    world.cars[0].along = 0.0;
    world.run(6_000);
    assert!(is_see_through(&world));
    world.put_back(0, world.cars[0].metres);
    world.step(&[]);
    world.step(&[]);
    assert!(!is_see_through(&world));
}

#[test]
fn nobody_steers() {
    let mut world = World::new(2);
    world.run(1_000);
    world.cars[0].is_driven = false;
    world.step(&[]);
    assert!(is_see_through(&world));
    world.cars[0].is_driven = true;
    world.run(2);
    assert!(!is_see_through(&world));
}

#[test]
fn driving_into_others() {
    let mut world = World::new(2);
    world.run(1_000);
    let mut lasts = || {
        world.stewards.shields[0].has_hit(world.time);
        let from = world.time;
        world.step(&[]);
        while is_see_through(&world) && world.time < from + 100_000 {
            world.step(&[]);
        }
        (world.time - from) / 1_000
    };
    assert_eq!([lasts(), lasts(), lasts(), lasts()], [0, 30, 60, 60]);
}

#[test]
fn reasons_overlap() {
    let mut world = World::new(2);
    world.run(10_000);
    world.stewards.shields[0].has_hit(world.time);
    world.stewards.shields[0].has_hit(world.time);
    world.cars[0].is_driven = false;
    world.run(1_000);
    world.cars[0].is_driven = true;
    world.run(1_000);
    let reasons = world.stewards.reasons(0);
    assert!(is_see_through(&world) && reasons.drove_into_others && !reasons.is_not_driven);
    world.run(28_100);
    assert!(!is_see_through(&world));
}

#[test]
fn solid_only_with_room() {
    // Somebody comes from behind with 20 m/s more, 60 m away.
    let clear = |gap: f64, along: f64| {
        let mut world = World::new(2);
        world.run(1_000);
        world.cars[0].is_driven = false;
        world.run(10);
        world.cars[0].is_driven = true;
        world.put(1, world.cars[0].metres - gap);
        world.cars[1].along = along;
        world.run(2);
        world
    };
    assert!(is_see_through(&clear(60.0, 70.0)));
    assert!(!is_see_through(&clear(90.0, 70.0)));
    assert!(!is_see_through(&clear(9.0, 50.0)));
    // Beside it for good, it stays so. 8 m are enough after 5 s.
    let mut world = clear(7.0, 50.0);
    world.run(9_000);
    assert!(is_see_through(&world));
    world.put(1, world.cars[0].metres - 9.0);
    world.cars[1].along = 50.1;
    world.run(2);
    assert!(!is_see_through(&world));
}

#[test]
fn two_at_one_place_turn_solid_one_after_the_other() {
    let mut world = World::new(2);
    world.run(1_000);
    world.put(1, world.cars[0].metres - 2.0);
    (world.cars[0].is_driven, world.cars[1].is_driven) = (false, false);
    world.run(10);
    (world.cars[0].is_driven, world.cars[1].is_driven) = (true, true);
    world.run(10);
    assert!(!world.stewards.is_see_through(0) && world.stewards.is_see_through(1));
}

/// Also before the lights go out, while no other reason counts.
#[test]
fn nobody_steers_at_the_lights() {
    let mut world = World::new(2);
    // On the grid the next one may stand a little nearer than a car needs to turn solid.
    world.put_back(1, 7.9);
    let mut look = |is_driven: bool, along: f64| {
        (world.cars[0].is_driven, world.cars[0].along) = (is_driven, along);
        (0..9_000).for_each(|_| world.stewards.see(0, &world.cars, &[]));
        (is_see_through(&world), world.stewards.reasons(0).any())
    };
    assert!(look(false, 0.0) == (true, true) && look(true, -9.0) == (false, false));
}
