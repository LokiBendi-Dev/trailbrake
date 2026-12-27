use super::*;

/// The cars drive at 50 m/s, so they need 0.4 s for each of the 150 pieces.
fn even(kinds: &[usize]) -> Reference {
    Reference { times: vec![vec![0.4; 150], vec![0.3; 150]], kinds: kinds.to_vec() }
}

/// Car 0 comes to `from`, leaves the road for `off` m, and drives at `speed` until that is judged.
fn leave(world: &mut World, from: f64, off: f64, speed: f64) {
    let start = world.cars[0].metres;
    while world.cars[0].metres < from.max(start) {
        world.step(&[]);
    }
    let from = world.cars[0].metres;
    world.cars[0].along = speed;
    while world.cars[0].metres < from + off + 101.0 {
        world.cars[0].is_off = world.cars[0].metres < from + off - 0.01;
        world.step(&[]);
    }
}

/// What the judge says of car 0 in its first lap, which gains so many s over `off` m and the 100 m after them.
fn first_lap(off: f64, gain: f64) -> bool {
    let mut world = World::with(2, Some(&even(&[0, 0])));
    let stretch = off + 100.0;
    leave(&mut world, 300.0, off, stretch / (stretch / SPEED - gain));
    let found = world.stewards.last_detour(0).unwrap();
    assert!((found - gain).abs() < 0.02, "{found}");
    !world.stewards.rulings().is_empty()
}

#[test]
fn half_a_second_is_free_in_the_first_lap() {
    assert!(!first_lap(200.0, 0.45) && first_lap(200.0, 0.55));
}

#[test]
fn over_a_long_way_a_twentieth_is_free() {
    // The reference needs 16 s, so 0.8 s are free.
    assert!(!first_lap(700.0, 0.75) && first_lap(700.0, 0.85));
}

/// What the judge says of car 0 in its third lap, which gains so many s on the clean laps over `off` m and the 100 m after
/// them: what it gained by the judge's own measure, and whether that is too much. The reference has `piece` s for each
/// piece, and the clean laps 0.4.
fn third_lap(piece: f64, off: f64, gain: f64) -> (f64, bool) {
    let mut world = World::with(2, Some(&Reference { times: vec![vec![piece; 150]], kinds: vec![0, 0] }));
    let stretch = off + 100.0;
    leave(&mut world, 7_000.0, off, stretch / (stretch / SPEED - gain));
    (world.stewards.last_detour(0).unwrap(), !world.stewards.rulings().is_empty())
}

#[test]
fn over_a_long_way_a_fiftieth_is_free_after_a_clean_lap() {
    for (gain, is_ruled) in [(0.45, false), (0.55, true)] {
        let (found, is) = third_lap(9.0, 200.0, gain);
        assert!((found - gain).abs() < 0.02 && is == is_ruled, "{found}");
    }
    // The clean laps need 32 s, so 0.64 s are free.
    assert!(!third_lap(9.0, 1_500.0, 0.58).1 && third_lap(9.0, 1_500.0, 0.7).1);
}

#[test]
fn a_car_has_to_be_quicker_than_both() {
    // Over 300 m the reference is 0.3 s quicker than the clean laps.
    for (gain, is_ruled) in [(0.75, false), (0.85, true)] {
        let (found, is) = third_lap(0.38, 200.0, gain);
        assert!((found - (gain - 0.3)).abs() < 0.02 && is == is_ruled, "{found}");
    }
    // The clean laps need 40 s and the reference 30 s, so 0.6 s are free, and not 0.8.
    assert!(!third_lap(0.3, 1_900.0, 10.53).1 && third_lap(0.3, 1_900.0, 10.7).1);
}

/// Each piece takes longer than the one before, so that another place gives another time.
#[test]
fn it_goes_by_the_place() {
    let times: Vec<f64> = (0..150).map(|i| 0.3 + 0.01 * i as f64).collect();
    let took = |from: f64, start: f64| {
        let mut world = World::with(1, Some(&Reference { times: vec![times.clone()], kinds: vec![0] }));
        world.put(0, start);
        world.stewards.see(0, &world.cars, &[]);
        leave(&mut world, from, 200.0, SPEED);
        world.stewards.last_detour(0).unwrap() + 6.0
    };
    let sum = |pieces: &mut dyn Iterator<Item = usize>| pieces.map(|i| times[i]).sum::<f64>();
    let is_near = |found: f64, sum: f64| (found - sum).abs() < 0.03;
    assert!(is_near(took(400.0, 0.0), sum(&mut (20..35))));
    // Half of the first piece and half of the last one.
    assert!(is_near(took(410.0, 0.0), sum(&mut (21..35)) + 0.5 * (times[20] + times[35])));
    // On the grid it is before the line, which is the end of a lap, and so it is after the line of the second one.
    assert!(is_near(took(-200.0, -200.0), sum(&mut (140..150).chain(0..5))));
    assert!(is_near(took(2_800.0, 2_500.0), sum(&mut (140..150).chain(0..5))));
}

#[test]
fn each_kind_of_car_has_its_own() {
    // As quick as the quick kind can be, which is 1.5 s better than the slow one.
    let speed = 20.0 / 0.3;
    let rulings = |kinds: &[usize], from: f64| {
        let mut world = World::with(2, Some(&even(kinds)));
        // The other car drives like that all the time.
        world.cars[1].along = speed;
        leave(&mut world, from, 200.0, speed);
        world.stewards.rulings().len()
    };
    assert_eq!((rulings(&[0, 1], 300.0), rulings(&[1, 0], 300.0)), (1, 0));
    // In the third lap the best clean laps count, and those of a quicker kind excuse nobody.
    assert_eq!((rulings(&[0, 1], 7_000.0), rulings(&[0, 0], 7_000.0)), (1, 0));
}

#[test]
fn it_has_to_fit() {
    let fits = |change: &dyn Fn(&mut Reference)| {
        let mut reference = even(&[0, 1]);
        change(&mut reference);
        reference.fits(LENGTH, 2)
    };
    assert!(fits(&|_| {}));
    for wrong in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(!fits(&|reference| reference.times[1][149] = wrong));
    }
    assert!(!fits(&|reference| reference.kinds[1] = 2) && !fits(&|reference| reference.kinds.push(0)));
    assert!(!fits(&|reference| reference.times[0].push(0.4)) && !fits(&|reference| reference.times = vec![vec![0.4; 150]; 17]));
    assert!(even(&[0, 1]).times[0].len() == pieces(LENGTH) && !even(&[0, 1]).fits(3_020.0, 2));
}

#[test]
fn the_hash_tells_references_apart() {
    let hash = |reference: Option<&Reference>| World::with(2, reference).stewards.hash();
    let mut other = even(&[0, 1]);
    other.times[1][149] += 1e-9;
    let hashes = [hash(None), hash(Some(&even(&[0, 1]))), hash(Some(&even(&[1, 0]))), hash(Some(&other))];
    assert!((0..4).all(|i| (0..i).all(|j| hashes[i] != hashes[j])));
}
