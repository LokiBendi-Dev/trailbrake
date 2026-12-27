//! Races with rules: what the judge says has to reach the right players. What it goes by has its tests in `sim/stewards`,
//! and what a race does with it those in `sim/race`.

use wire::{Flag, Outing, Rules};

use super::*;

/// One packet in five gets lost.
const STORM: Weather = Weather { lost: 200, ..ROUGH };

fn three_laps() -> Settings {
    Settings { practice_minutes: 1, race_laps: 3, ..settings() }
}

/// Two players, a moment after the lights have gone out. Berta stands behind Anna.
fn started(mut net: Net, weather: Weather) -> Net {
    for name in ["Anna", "Berta"] {
        net.join(name, weather);
        net.run(2 * SECOND);
    }
    for seat in &mut net.seats {
        seat.guest.set_ready(true);
    }
    net.run_until(30 * SECOND, |net| net.host.phase() == Phase::Race && net.host.tick() > net.host.go_at() + 500);
    net
}

fn field(net: &Net) -> &race::Field {
    net.host.running.as_ref().unwrap().field()
}

fn metres(net: &Net, place: usize) -> f64 {
    field(net).runners()[place].progress().metres()
}

/// How solid Anna sees Berta's car.
fn solid(net: &Net) -> f64 {
    net.other(0, 1).unwrap().visibility
}

fn is_ruling(note: &Note) -> bool {
    matches!(note, Note::OffRoad { name, account, .. } if name == "Berta" && account.ruled.is_some())
}

/// Berta goes backwards from the grid, while Anna drives away. All know it, although packets get lost.
#[test]
fn whoever_goes_the_wrong_way_is_see_through_for_all() {
    let mut net = started(Net::new(three_laps()), STORM);
    net.seats[1].hands.is_backwards = true;
    net.run_until(10 * SECOND, |net| field(net).is_see_through(1));
    net.run(400);
    assert!(net.guest(1).rules().is_wrong_way && net.guest(1).is_see_through() && !net.guest(0).is_see_through());
    assert!(net.guest(0).rules() == Rules::NONE);
    // From far, too, where a car that was only put back would be solid again.
    assert!((net.host.state(0).unwrap().chassis.position - net.host.state(1).unwrap().chassis.position).length() > 20.0);
    assert!(solid(&net) <= 0.5);
    net.run_until(20 * SECOND, |net| matches!(net.guest(0).rules().flag, Flag::None) && field(net).time() > 15_000);
}

#[test]
fn a_server_without_rules_has_no_judge() {
    let mut net = started(Net::new(Settings { has_rules: false, ..three_laps() }), CALM);
    net.seats[1].hands.is_backwards = true;
    net.run(6 * SECOND);
    assert!(metres(&net, 1) < -25.0 && field(&net).stewards().is_none() && !net.guest(0).board().unwrap().has_rules);
    assert!(net.guest(1).rules() == Rules::NONE && !net.guest(1).is_see_through() && solid(&net) > 0.9);
    net.seats[1].is_mute = true;
    net.run(400);
    assert!(!net.guest(1).is_see_through() && !net.has_note(|note| matches!(note, Note::Stall { .. })));
}

/// Both are slow somewhere in the second lap, the first one that counts, and there Berta is quick beside the road in the
/// third. Both get the same table, although packets get lost.
#[test]
fn a_ruling_reaches_its_player() {
    let mut net = started(Net::new(three_laps()), STORM);
    for (until, speed, aside) in [(955.0, 22.0, 0.0), (1_240.0, 10.0, 0.0), (2_010.0, 22.0, 0.0), (2_012.0, 22.0, 9.0)] {
        (net.seats[0].hands.speed, net.seats[1].hands.speed, net.seats[1].hands.aside) = (speed, speed, aside);
        net.run_until(50 * SECOND, |net| metres(net, 1) > until);
    }
    net.run_until(10 * SECOND, |net| net.guest(1).rules().outing == Outing::Off);
    assert!(net.guest(0).rules().outing == Outing::None);
    net.seats[1].hands.aside = 0.0;
    net.run_until(10 * SECOND, |net| matches!(net.guest(1).rules().outing, Outing::Back { .. }));
    net.run_until(20 * SECOND, |net| net.has_note(is_ruling));
    net.run(400);
    let own = |net: &Net, seat: usize, place: usize| net.guest(seat).board().unwrap().player(place).unwrap().ruling;
    let ruling = own(&net, 1, 1).unwrap();
    assert!(own(&net, 0, 1) == Some(ruling) && own(&net, 0, 0).is_none() && ruling.tick >= net.guest(1).joined_at());
    // The log says how it came about.
    let Some(Note::OffRoad { account, lap, .. }) = net.notes.iter().find(|note| is_ruling(note)) else { panic!() };
    let measure = account.measure.unwrap();
    assert!((ruling.gained as f64 * tb_types::DT - account.ruled.unwrap()).abs() < 1e-3 && (lap - 954.16).abs() < 1.0);
    assert!((measure.time - account.took - account.ruled.unwrap()).abs() < 1e-9 && measure.against == Against::CleanTimes, "{account:?}");
    assert!(account.from > 2_010.0 && account.to > account.from + 100.0 && account.at == ruling.tick - net.host.go_at() + 1);
    assert!(net.notes.iter().filter(|note| is_ruling(note)).count() == 1);
}

/// Without the computer's drivers, too. A track that nobody has practised on has no such lap.
#[test]
fn the_first_lap_has_the_reference() {
    for has_line in [true, false] {
        let net = started(if has_line { Net::with_line(three_laps()) } else { Net::new(three_laps()) }, CALM);
        let measure = field(&net).stewards().unwrap().measure(1, 300.0, 500.0);
        assert!(measure.is_some_and(|measure| measure.against == Against::Reference) == has_line);
    }
}

/// Berta's inputs stay out for so long, and then drive on for 3 s.
fn stall(net: &mut Net, time: u64) {
    net.seats[1].is_mute = true;
    net.run(time);
    net.seats[1].is_mute = false;
    net.run(3 * SECOND);
}

fn stalls(net: &Net) -> Vec<u32> {
    let count = |note: &Note| if let Note::Stall { count, .. } = note { Some(*count) } else { None };
    net.notes.iter().filter_map(count).collect()
}

/// Nobody can touch a car that nobody steers.
#[test]
fn a_stalled_player_is_see_through() {
    let mut net = started(Net::new(three_laps()), CALM);
    net.run(2 * SECOND);
    stall(&mut net, 200);
    assert!(stalls(&net).is_empty() && !field(&net).is_see_through(1));
    net.seats[1].is_mute = true;
    net.run(400);
    assert!(field(&net).is_see_through(1) && solid(&net) <= 0.5 && stalls(&net) == [1]);
    net.seats[1].is_mute = false;
    net.run_until(10 * SECOND, |net| !field(net).is_see_through(1));
    // On a way that gets longer at once, all inputs are late until the game's clock has moved.
    net.seats[1].weather = Weather { delay: 150_000, ..CALM };
    net.run(5 * SECOND);
    assert!(stalls(&net) == [1, 2]);
    // Being put back isn't a stall, though the first input takes 300 ms there.
    net.seats[1].guest.put_back();
    net.run(5 * SECOND);
    assert!(stalls(&net) == [1, 2] && net.drives(1));
}

/// Whoever does it often has nothing of it, if the server's owner wants that.
#[test]
fn from_the_third_stall_on_the_car_is_off_the_road() {
    for drops_stalled in [true, false] {
        let mut net = started(Net::new(Settings { drops_stalled, ..three_laps() }), CALM);
        net.run(2 * SECOND);
        for count in 1..=4 {
            net.seats[1].is_mute = true;
            net.run(600);
            let is_there = field(&net).runners()[1].is_on_road();
            assert!(is_there == (count < 3 || !drops_stalled) && stalls(&net).len() == count, "{count}");
            net.seats[1].is_mute = false;
            net.run_until(8 * SECOND, |net| net.drives(1) && field(net).runners()[1].is_on_road());
            net.run(3 * SECOND);
            assert!(net.went(1) > 0.002);
        }
    }
}

/// Neither stalls nor rulings do. And a car that is see-through at the end stays so while somebody may be inside it.
#[test]
fn nothing_goes_over_into_the_next_race() {
    let mut net = started(Net::new(Settings { race_laps: 1, ..three_laps() }), CALM);
    for seat in &mut net.seats {
        seat.hands.speed = 22.0;
    }
    net.run(2 * SECOND);
    stall(&mut net, 600);
    net.run_until(60 * SECOND, |net| (0..2).all(|place| matches!(field(net).runners()[place].fate(), race::Fate::Finished(_))));
    net.host.players[1].as_mut().unwrap().ruling = Some(wire::Ruling { tick: 5, gained: 700 });
    net.seats[1].is_mute = true;
    net.run_until(10 * SECOND, |net| net.host.phase() == Phase::Results);
    assert!(net.player(1).unwrap().is_apart && !net.player(0).unwrap().is_apart && stalls(&net) == [1]);
    net.seats[1].is_mute = false;
    net.run_until(40 * SECOND, |net| net.host.phase() == Phase::Practice);
    for seat in &mut net.seats {
        seat.guest.set_ready(true);
    }
    net.run_until(30 * SECOND, |net| net.host.phase() == Phase::Race && net.host.tick() > net.host.go_at() + 2_500);
    assert!(net.guest(1).board().unwrap().players.iter().all(|entry| entry.ruling.is_none()));
    stall(&mut net, 600);
    assert!(stalls(&net) == [1, 1]);
}
