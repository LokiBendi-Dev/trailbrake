//! How opponents get away from the grid, against a person who holds the throttle down, and how well they keep their
//! places against somebody from behind, up to the end of the third bend.

use race::{Fate, Order};
use racecraft::{field_of, Contest, Seat, Start, Tyres};
use tb_types::{Aids, ControlInput, DT};

use crate::attacker::{Attacker, Skill};
use crate::limits::{follow, side_by_side, Contact, Findings};
use crate::whole::{Choice, Ring};

/// The way that is timed, in m.
const WAY: f64 = 60.0;
/// How much later than the person the strongest and the weakest opponent may be there, in s.
const STRONGEST: f64 = 0.01;
const WEAKEST: f64 = 0.21;
/// So many places they may lose to the attacker on average. They lose 1.0 in 120 starts, and lost 2.0 when they followed
/// each other from as far as they follow a person.
const MOST_LOST: f64 = 1.5;
/// Where somebody stands who never sets off, by turns: how many cars are ahead of them. After so many ticks, every opponent
/// has to be so many m away from its place on the grid, and has hit nobody faster than so many m/s.
const STAYS: [usize; 4] = [0, 1, 4, 7];
const GONE: (u64, f64) = (30_000, 150.0);
const TOUCHES: f64 = 1.0;

/// The time in s that the first car on the grid takes for `WAY`. A person stands behind it, or is it.
fn time(ring: &Ring, share: Option<f64>) -> Result<f64, String> {
    let mut seats = vec![Seat::Person(ring.car())];
    let mut grid = vec![0];
    if let Some(share) = share {
        seats.push(Seat::Driver(share));
        grid.insert(0, 1);
    }
    let car = grid[0];
    let start = Start { seats, grid, laps: 1, tyres: Tyres::Warm, seed: 1 };
    let mut contest = ring.contest(&start)?;
    let speeds = sim::info(&ring.car()).shift_speeds;
    let begin = contest.field().runners()[car].progress().metres();
    let mut input = ControlInput { throttle: 1.0, aids: Aids::ALL, ..ControlInput::NONE };
    while contest.field().time() < 20_000 {
        let runner = &contest.field().runners()[0];
        let snapshot = runner.snapshot();
        let is_first = car == 0 && runner.fate() == Fate::Racing;
        let up = speeds.get((snapshot.gear.max(1) - 1) as usize);
        if is_first && snapshot.next_gear == snapshot.gear && up.is_some_and(|up| snapshot.engine_speed >= *up) {
            input.shift_up = input.shift_up.wrapping_add(1);
        }
        contest.step(&[if car == 0 { Order { input, ..Order::NONE } } else { Order::NONE }]);
        if contest.field().runners()[car].progress().metres() - begin >= WAY {
            return Ok(contest.field().time() as f64 * DT);
        }
    }
    Err(String::from("a car doesn't get away"))
}

/// How many opponents there are, and how strong.
const OPPONENTS: usize = 11;
const STRENGTH: f64 = 100.0;
/// How many cars the attacker has ahead of it on the grid, by turns. Mostly it starts last.
const AHEAD: [usize; 6] = [11, 11, 8, 11, 5, 11];

/// The places that the attacker has won at each mark, and what else happened.
fn attack(ring: &Ring, skill: &Skill, seed: u64) -> Result<([f64; 4], Findings), String> {
    let mut seats = vec![Seat::Person(ring.car())];
    seats.extend(field_of(STRENGTH, OPPONENTS, seed).iter().map(|share| Seat::Driver(*share)));
    let ahead = AHEAD[seed as usize % AHEAD.len()];
    let mut grid: Vec<usize> = (1..seats.len()).collect();
    grid.insert(ahead, 0);
    let start = Start { seats, grid, laps: 1, tyres: Tyres::Warm, seed };
    let contest = ring.contest(&start)?;
    let mut attacker = Attacker::new(ring, skill);
    let marks = ring.marks.start;
    let (mut won, mut passed) = ([0.0; 4], 0);
    let found = follow(
        ring,
        contest,
        |contest| attacker.order(contest, 0),
        |contest| {
            let field = contest.field();
            while passed < marks.len() && field.runners()[0].progress().metres() >= marks[passed] {
                let place = field.order().iter().position(|&seat| seat == 0).unwrap_or(0);
                won[passed] = ahead as f64 - place as f64;
                passed += 1;
            }
            passed == marks.len() || field.time() > 60_000
        },
    )?;
    if passed == marks.len() { Ok((won, found)) } else { Err(format!("start {seed}: the attacker doesn't get there")) }
}

/// Somebody stands on the grid with the brake held, as one does who isn't back yet. What the others do wrong then.
fn stay(ring: &Ring, seed: u64) -> Result<Vec<String>, String> {
    let ahead = STAYS[seed as usize % STAYS.len()];
    let mut seats = vec![Seat::Person(ring.car())];
    seats.extend(field_of(20.0 + 10.0 * seed as f64, OPPONENTS, seed).iter().map(|share| Seat::Driver(*share)));
    let mut grid: Vec<usize> = (1..seats.len()).collect();
    grid.insert(ahead, 0);
    let places = grid.clone();
    let start = Start { seats, grid, laps: 1, tyres: Tyres::Warm, seed };
    let contest = ring.contest(&start)?;
    let metres = |contest: &Contest| -> Vec<f64> {
        contest.field().runners().iter().map(|runner| runner.progress().metres()).collect()
    };
    let (begin, mut end) = (metres(&contest), Vec::new());
    let stands = ControlInput { brake: 1.0, aids: Aids::ALL, ..ControlInput::NONE };
    let found = follow(
        ring,
        contest,
        |_| Order { input: stands, ..Order::NONE },
        |contest| {
            end = metres(contest);
            contest.field().time() > GONE.0
        },
    )?;
    let mut wrong = Vec::new();
    for (place, &seat) in places.iter().enumerate() {
        let way = end[seat] - begin[seat];
        if seat != 0 && way < GONE.1 {
            wrong.push(format!("start {seed}, somebody stands in place {}: place {} only gets {way:.0} m away", ahead + 1, place + 1));
        }
    }
    for contact in found.contacts.iter().filter(|contact| contact.speed > TOUCHES) {
        wrong.push(format!("start {seed}, somebody stands in place {}: {contact:.1?}", ahead + 1));
    }
    Ok(wrong)
}

/// The mean, and how far off it may be.
fn mean(numbers: &[f64]) -> (f64, f64) {
    let count = numbers.len().max(2) as f64;
    let mean = numbers.iter().sum::<f64>() / count;
    let spread = numbers.iter().map(|number| (number - mean) * (number - mean)).sum::<f64>() / (count - 1.0);
    (mean, (spread / count).sqrt())
}

/// `races starts [COUNT]`: how they get away, and so many starts with an attacker.
pub fn starts(car: &Choice, words: &[String]) -> Result<(), String> {
    let count = words.first().map_or(Ok(0), |word| word.parse::<u64>()).map_err(|_| "see src/main.rs")?;
    let ring = Ring::real(car)?;
    // Each part tells something else, so all of them come, also if one before has failed.
    let parts = [get_away(&ring), stand(&ring), if count > 0 { defend(&ring, count) } else { Ok(()) }];
    let failed: Vec<String> = parts.into_iter().filter_map(|part| part.err()).collect();
    if failed.is_empty() { Ok(()) } else { Err(failed.join("; ")) }
}

/// Starts in which somebody stays on the grid.
fn stand(ring: &Ring) -> Result<(), String> {
    let mut wrong = Vec::new();
    for result in side_by_side(2 * STAYS.len() as u64, |seed| stay(ring, seed)) {
        wrong.extend(result?);
    }
    wrong.iter().for_each(|wrong| println!("  {wrong}"));
    if wrong.is_empty() { Ok(()) } else { Err(String::from("somebody doesn't get past a person who stays on the grid, or hits them")) }
}

fn defend(ring: &Ring, count: u64) -> Result<(), String> {
    let skill = Skill::new(ring);
    let marks = ring.marks.start;
    let (mut won, mut contacts) = (vec![Vec::new(); marks.len()], Vec::new());
    for result in side_by_side(count, |seed| attack(ring, &skill, seed)) {
        let (places, found) = result?;
        won.iter_mut().zip(places).for_each(|(all, places)| all.push(places));
        contacts.extend(found.contacts.into_iter().filter(|contact| contact.speed > 2.0));
    }
    println!("{count} starts with an attacker, mostly from the last place, against {OPPONENTS} of strength {STRENGTH}");
    for (mark, won) in marks.iter().zip(&won) {
        let (mean, error) = mean(won);
        println!("  {mean:5.2} places lost to it by {mark:.0} m, give or take {error:.2}");
    }
    let told = |what: &str, is_it: &dyn Fn(&Contact) -> bool| {
        let speeds: Vec<f64> = contacts.iter().filter(|contact| is_it(contact)).map(|contact| contact.speed).collect();
        let most = speeds.iter().fold(0.0_f64, |most, speed| most.max(*speed));
        println!("  {} times {what} above 2 m/s, at up to {most:.1}", speeds.len());
    };
    told("it touched somebody ahead", &|contact| contact.behind == 0);
    // Nearly always it moves across into the one beside it.
    told("it touched somebody level or behind", &|contact| contact.ahead == 0);
    told("others touched", &|contact| contact.behind != 0 && contact.ahead != 0);
    let lost = mean(&won[marks.len() - 1]).0;
    if lost > MOST_LOST { Err(format!("the opponents lose {lost:.2} places, and {MOST_LOST} are allowed")) } else { Ok(()) }
}

fn get_away(ring: &Ring) -> Result<(), String> {
    let (person, strongest, weakest) = (time(ring, None)?, time(ring, Some(1.0))?, time(ring, Some(0.6))?);
    println!(
        "{WAY} m from the grid: {person:.3} s at full throttle, {strongest:.3} s at strength 100 and {weakest:.3} s at 0"
    );
    if strongest > person + STRONGEST || weakest > person + WEAKEST || weakest < strongest {
        return Err(String::from("the opponents don't get away as they should"));
    }
    Ok(())
}
