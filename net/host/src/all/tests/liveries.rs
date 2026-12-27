//! Which car has which livery.

use super::*;

fn join(net: &mut Net, name: &str, livery: u8) -> usize {
    let address = home(net.seats.len());
    net.ask(name, CALM, address, Role::Driver { setup: [None; 8], livery })
}

/// By place, as this player's board has them. No two are the same.
#[track_caller]
pub(super) fn liveries(net: &Net, seat: usize) -> Vec<(u8, u8)> {
    let all: Vec<(u8, u8)> = net.guest(seat).board().unwrap().players.iter().map(|entry| (entry.place, entry.livery)).collect();
    for (i, one) in all.iter().enumerate() {
        assert!(one.1 < wire::LIVERIES && all[..i].iter().all(|other| other.1 != one.1), "{all:?}");
    }
    all
}

/// The first one with a wish has it, and the next gets the first free one. So does who wants one that doesn't exist.
#[test]
fn a_wish_is_granted_once() {
    let mut net = Net::new(settings());
    for (name, livery) in [("Anna", 3), ("Berta", 3), ("Eve", 200), ("Clara", 12)] {
        join(&mut net, name, livery);
        net.run(SECOND);
    }
    assert!(liveries(&net, 0) == [(0, 3), (1, 0), (2, 1), (3, 12)] && liveries(&net, 3) == liveries(&net, 0));
    // Who leaves gives it back, and nobody else changes. A new setup is no new wish.
    net.seats[0].guest.leave();
    net.seats[1].guest.change_setup([Some(1.0); 8]);
    net.run(SECOND);
    assert!(liveries(&net, 1) == [(1, 0), (2, 1), (3, 12)]);
    join(&mut net, "Dora", 3);
    net.run(SECOND);
    assert!(liveries(&net, 1) == [(0, 3), (1, 0), (2, 1), (3, 12)]);
}

/// For a short while in practice it is the same place. Later, and on a new server, the wish counts again.
#[test]
fn who_comes_back_has_the_old_one_or_the_wish() {
    let mut net = Net::new(settings());
    join(&mut net, "Anna", 5);
    join(&mut net, "Berta", 5);
    net.run(SECOND);
    let before = liveries(&net, 0);
    let loser = if before[0].1 == 5 { 1 } else { 0 };
    for time in [3 * SECOND, 8 * SECOND] {
        let seat = net.seats.iter().position(|seat| seat.guest.place() == Some(loser)).unwrap();
        net.seats[seat].is_cut = true;
        net.run(time);
        net.seats[seat].is_cut = false;
        net.run_until(2 * SECOND, |net| net.drives(seat));
        net.run(SECOND);
        assert!(liveries(&net, seat) == before && liveries(&net, 1 - seat) == before);
    }
    // The new server hears of the wish again, also after another setup.
    for seat in &mut net.seats {
        seat.guest.change_setup([Some(1.0); 8]);
    }
    net.run(SECOND);
    net.start_anew();
    net.run_until(20 * SECOND, |net| net.host.player_count() == 2 && net.drives(0) && net.drives(1));
    net.run(SECOND);
    assert!(liveries(&net, 0).iter().any(|(_, livery)| *livery == 5) && liveries(&net, 0) == liveries(&net, 1));
}

/// Twelve cars with the computer's. A late player gets a free one, and none of the others changes. Who is away for a
/// while in a race finds their own, also if the one that they wanted is free by then.
#[test]
fn nobody_changes_in_a_race() {
    let mut net = Net::with_opponents(Settings { practice_minutes: 1, race_laps: 9, ..settings() });
    for name in ["Anna", "Berta"] {
        join(&mut net, name, 4);
        net.run(2 * SECOND);
    }
    for seat in &mut net.seats {
        seat.guest.set_ready(true);
    }
    net.run_until(12 * SECOND, |net| net.host.phase() == Phase::Race);
    net.run(SECOND);
    let before = liveries(&net, 0);
    assert!(before.len() == 12 && before[..2] == [(0, 4), (1, 0)]);
    let taken = before[2].1;
    join(&mut net, "Clara", taken);
    net.run(SECOND);
    let place = net.place(2) as u8;
    let after = liveries(&net, 0);
    let others = |all: &[(u8, u8)]| all.iter().copied().filter(|(at, _)| *at != place).collect::<Vec<_>>();
    assert!(after.len() == 12 && others(&after) == others(&before) && after == liveries(&net, 2));
    net.seats[1].is_cut = true;
    net.run(7 * SECOND);
    assert!(net.stage(1) == Some(Stage::Away));
    net.seats[0].guest.leave();
    net.run(100);
    net.seats[1].is_cut = false;
    net.run_until(10 * SECOND, |net| net.stage(1) == Some(Stage::Present));
    net.run(SECOND);
    assert!(net.host.phase() == Phase::Race && liveries(&net, 1) == after[1..]);
}
