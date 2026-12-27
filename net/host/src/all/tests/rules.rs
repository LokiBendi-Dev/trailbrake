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
    // Being put back isn't a stall, though the first input takes 300 ms on a long way.
    net.seats[1].weather = Weather { delay: 150_000, ..CALM };
    net.run(5 * SECOND);
    net.seats[1].guest.put_back();
    net.run(5 * SECOND);
    assert!(stalls(&net) == [1] && net.drives(1));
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

/// How often a connection fails, and for how long.
#[derive(Clone, Copy)]
struct Outages {
    name: &'static str,
    /// In ms, on average from the end of one to the next.
    apart: f64,
    /// In ms.
    length: fn(share: f64) -> f64,
    /// Packets come that much later instead of getting lost.
    is_slow: bool,
}

const FEW: usize = 4;

/// How often honest players with bad connections stall, for `Settings::drops_stalled`. It measures and checks nothing.
#[test]
#[ignore]
fn measure_honest_stalls() {
    let bad = [
        Outages { name: "busy Wi-Fi: 20 to 100 ms, every 5 s", apart: 5e3, length: |share| 20.0 + 80.0 * share, is_slow: false },
        Outages { name: "bad Wi-Fi: 100 ms on average, every 10 s", apart: 1e4, length: |share| -100.0 * share.ln(), is_slow: false },
        Outages { name: "mobile: 50 to 300 ms, every 30 s", apart: 3e4, length: |share| 50.0 + 250.0 * share, is_slow: false },
        Outages { name: "mobile, moving: 200 ms on average, every 20 s", apart: 2e4, length: |share| -200.0 * share.ln(), is_slow: false },
        Outages { name: "full line: 50 to 400 ms later, every 20 s", apart: 2e4, length: |share| 50.0 + 350.0 * share, is_slow: true },
        Outages { name: "always 200 ms, every 10 s", apart: 1e4, length: |_| 200.0, is_slow: false },
        Outages { name: "always 250 ms, every 10 s", apart: 1e4, length: |_| 250.0, is_slow: false },
        Outages { name: "always 300 ms, every 10 s", apart: 1e4, length: |_| 300.0, is_slow: false },
        Outages { name: "always 350 ms, every 10 s", apart: 1e4, length: |_| 350.0, is_slow: false },
        Outages { name: "5% of all packets lost", apart: 1e9, length: |_| 0.0, is_slow: false },
    ];
    // One of them by its number, so that several programs can work side by side.
    let only = std::env::var("ONLY").ok().and_then(|word| word.parse::<usize>().ok());
    for (_, outages) in bad.into_iter().enumerate().filter(|(i, _)| only.is_none_or(|only| only == *i)) {
        let (mut minutes, mut count, mut races, mut dropped, mut fails) = (0.0, 0, 0, 0, 0);
        for seed in 1..=5 {
            let mut net = Net::new(Settings { race_laps: 5, has_contact: false, ..three_laps() });
            net.random = Random(seed * 7919);
            let weather = if outages.apart > 1e6 { Weather { lost: 50, ..ROUGH } } else { ROUGH };
            for i in 0..FEW {
                net.join(&format!("P{i}"), weather);
                net.run(500);
            }
            net.seats.iter_mut().for_each(|seat| seat.guest.set_ready(true));
            net.run_until(100 * SECOND, |net| net.host.phase() == Phase::Race && net.host.tick() > net.host.go_at() + 3_000);
            let began = net.host.tick();
            let share = |net: &mut Net| (1 + net.random.below(1_000_000)) as f64 / 1e6;
            let mut next: Vec<(f64, f64)> = (0..FEW).map(|_| (-outages.apart * share(&mut net).ln(), 0.0)).collect();
            while net.host.phase() == Phase::Race && net.host.tick() < began + 200 * SECOND {
                let time = (net.host.tick() - began) as f64;
                for i in 0..FEW {
                    if time >= next[i].0 && next[i].1 <= next[i].0 {
                        next[i].1 = time + (outages.length)(share(&mut net));
                        fails += 1;
                    }
                    let is_out = time >= next[i].0 && time < next[i].1;
                    if time >= next[i].0 && !is_out {
                        next[i] = (time - outages.apart * share(&mut net).ln(), 0.0);
                    }
                    if outages.is_slow {
                        // All that is sent meanwhile comes together at the end.
                        let more = if is_out { ((next[i].1 - time) * 1e3) as u64 } else { 0 };
                        net.seats[i].weather = Weather { delay: weather.delay + more, ..weather };
                    } else {
                        net.seats[i].is_cut = is_out;
                    }
                }
                net.pass();
            }
            minutes += FEW as f64 * (net.host.tick() - began) as f64 / 6e4;
            for i in 0..FEW {
                let own = net.notes.iter().filter(|note| matches!(note, Note::Stall { name, .. } if *name == format!("P{i}"))).count();
                (count, races, dropped) = (count + own, races + 1, dropped + (own > 2) as u32);
            }
        }
        println!(
            "{:<46} {fails:4} outages, {count:3} stalls in {minutes:.0} min: {:.2} in 10 min; {dropped} of {races} players over two in a race",
            outages.name,
            count as f64 / minutes * 10.0
        );
    }
}
