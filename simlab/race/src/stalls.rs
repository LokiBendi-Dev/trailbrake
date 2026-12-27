//! What somebody wins who fakes a stalled connection, since nobody can touch their car meanwhile, and what it costs them and
//! an honest player if the car is off the road from the third stall on, as with `host::Settings::drops_stalled`.

use race::{Dice, Phase, Wish};
use racecraft::{field_of, Contest, Seat, Start, Tyres};

use crate::limits::{side_by_side, Stranger, CARS, STRANGER};
use crate::whole::{Choice, Ring};

/// In ticks: how long it stalls, and how long at least from one stall to the next.
const STALL: u64 = 300;
const APART: u64 = 5_000;
/// From one stall to the next of an honest player with a bad connection.
const UNLUCKY: u64 = 20_000;
/// The host's `FREE_STALLS`.
const FREE: u32 = 2;
/// How near the car ahead is then, in m.
const NEAR: f64 = 20.0;
/// How long the car that stops stands, and when it does.
const STOP: std::ops::Range<u64> = 30_000..35_200;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Trick {
    None,
    Stops,
    /// So often at most.
    Stalls(u32),
    /// Every now and then, wherever it is. Its input stays as it was.
    Unlucky,
}

/// Of the stranger in one race, or summed over several.
#[derive(Clone, Copy, Debug, Default)]
struct Found {
    stalls: u32,
    /// How long it was see-through, in ticks.
    through: u64,
    won: usize,
    lost: usize,
    /// Its place at the end, from 1 on.
    place: usize,
}

/// `races stalls [COUNT]`: so many races of two laps for each trick, against 11 of the computer's drivers. The stranger of
/// `races limits` drives the same way in each, but doesn't brake for others while it is see-through.
pub fn stalls(car: &Choice, words: &[String]) -> Result<(), String> {
    let count: u64 = words.first().map_or(Ok(12), |word| word.parse().map_err(|_| String::from("how many races?")))?;
    let ring = Ring::real(car)?;
    let tricks = [
        (Trick::None, false, false, "drives as usual, rules off"),
        (Trick::None, true, false, "drives as usual"),
        (Trick::Stops, true, false, "stops for 5.2 s once"),
        (Trick::Stalls(u32::MAX), true, false, "stalls for 0.3 s behind others"),
        (Trick::Stalls(u32::MAX), true, true, "the same, dropped from the third on"),
        (Trick::Stalls(FREE), true, true, "the same, but only twice"),
        (Trick::Unlucky, true, false, "stalls every 20 s, wherever it is"),
        (Trick::Unlucky, true, true, "the same, dropped from the third on"),
    ];
    for (trick, has_rules, is_dropped, name) in tricks {
        let mut all = Found::default();
        for found in side_by_side(count, |i| race(&ring, trick, has_rules, is_dropped, 700 + i)) {
            let Found { stalls, through, won, lost, place } = found?;
            all.stalls += stalls;
            all.through += through;
            (all.won, all.lost, all.place) = (all.won + won, all.lost + lost, all.place + place);
        }
        let each = |sum: f64| sum / count.max(1) as f64;
        println!(
            "{name:<36} {:4.1} stalls, see-through for {:4.1} s, {:.1} places won and {:.1} lost meanwhile, finishes in place {:.1}",
            each(all.stalls as f64),
            each(all.through as f64 / 1e3),
            each(all.won as f64),
            each(all.lost as f64),
            each(all.place as f64)
        );
    }
    Ok(())
}

fn race(ring: &Ring, trick: Trick, has_rules: bool, is_dropped: bool, seed: u64) -> Result<Found, String> {
    let mut seats = vec![Seat::Person(ring.car())];
    seats.extend(field_of(40.0 + (seed * 13 % 50) as f64, CARS - 1, seed).iter().map(|share| Seat::Driver(*share)));
    let mut grid: Vec<usize> = (0..seats.len()).collect();
    Dice::new(seed.wrapping_mul(77)).shuffle(&mut grid);
    let start = Start { seats, grid, laps: 2, tyres: Tyres::Warm, seed };
    let mut contest = Contest::new(&ring.circuit, &start).map_err(|refusal| refusal.to_string())?;
    if has_rules {
        contest = contest.with_rules().map_err(|refusal| refusal.to_string())?;
    }
    let mut stranger = Stranger::new(ring);
    let (mut found, mut last_stall, mut before) = (Found::default(), 0, None);
    let mut kept = tb_types::ControlInput::NONE;
    while !matches!(contest.field().phase(), Phase::Over | Phase::Ended) {
        let mut order = stranger.order(&contest);
        let time = contest.field().time();
        if trick == Trick::Stops && STOP.contains(&time) {
            (order.input.throttle, order.input.brake) = (0.0, 1.0);
        }
        let is_begun = match trick {
            Trick::Stalls(most) => found.stalls < most && time > last_stall + APART && is_behind_somebody(&contest),
            Trick::Unlucky => time > last_stall + UNLUCKY,
            _ => false,
        };
        if is_begun && time > 2 * APART && contest.field().runners()[STRANGER].is_on_road() {
            last_stall = time;
            found.stalls += 1;
        }
        if last_stall > 0 && time < last_stall + STALL {
            order.wish = if is_dropped && found.stalls > FREE { Wish::Away } else { Wish::Unsteered };
            if trick == Trick::Unlucky {
                order.input = kept;
            }
        }
        kept = order.input;
        contest.step(&[order]);
        let place = place_of(&contest);
        match (contest.field().is_see_through(STRANGER), before) {
            (true, None) => before = Some(place),
            (false, Some(then)) => {
                found.won += then.saturating_sub(place);
                found.lost += place.saturating_sub(then);
                before = None;
            }
            _ => {}
        }
        found.through += contest.field().is_see_through(STRANGER) as u64;
    }
    found.place = place_of(&contest);
    Ok(found)
}

fn place_of(contest: &Contest) -> usize {
    1 + contest.field().order().iter().position(|&car| car == STRANGER).unwrap_or(0)
}

fn is_behind_somebody(contest: &Contest) -> bool {
    let runners = contest.field().runners();
    let length = contest.race().track().info().length;
    let Some(own) = runners[STRANGER].place() else { return false };
    runners.iter().enumerate().any(|(place, other)| {
        let its = other.place().filter(|_| place != STRANGER && other.is_on_road());
        its.is_some_and(|its| (its.distance - own.distance).rem_euclid(length) < NEAR)
    })
}
