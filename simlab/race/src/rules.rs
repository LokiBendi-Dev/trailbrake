//! Whether opponents and rules are as they were, by races on the oval of `simlab/physics`. Its car and its track are
//! nobody's to improve, so only a change of the code changes them. One race is with a car that has more grip, a wing and
//! long gears, since some numbers of `racecraft` grow with the car and are nothing special for the usual one.

use std::sync::Arc;

use race::{Digest, Fate, Order, Wish};
use racecraft::{Circuit, Tyres, RULES};
use stewards::Flag;
use replay::FileHash;
use tape::{Header, Place};
use tb_types::{Aids, ControlInput};

use crate::whole::{drive_by, files, play_back, read, Driven, Marks, Ring};

const CAR: &str = "simlab/physics/reference.car";
const TRACK: &str = "simlab/physics/reference.track";
const SOURCE: &str = "sim/racecraft/src/all/rules.rs";
const LINE: &str = "pub const RULES: u64 = ";

/// What the quicker car has instead.
const QUICKER: [(&str, &str); 7] = [
    ("downforce_front = 0.05", "downforce_front = 0.8"),
    ("downforce_rear = 0.10", "downforce_rear = 1.2"),
    ("final_ratio = 4.1", "final_ratio = 2.9"),
    ("grip_forward = 1.15", "grip_forward = 1.5"),
    ("grip_left = 1.10", "grip_left = 1.4"),
    ("grip_forward = 1.17", "grip_forward = 1.55"),
    ("grip_left = 1.13", "grip_left = 1.45"),
];

fn quicker(text: &str) -> Result<String, String> {
    let mut text = String::from(text);
    for (line, other) in QUICKER {
        if text.matches(line).count() != 1 {
            return Err(format!("{CAR} hasn't `{line}` once"));
        }
        text = text.replace(line, other);
    }
    Ok(text)
}

fn oval(is_quicker: bool) -> Result<Ring, String> {
    let (track_text, mut car_text) = (read(TRACK)?, read(CAR)?);
    if is_quicker {
        car_text = quicker(&car_text)?;
    }
    let track = track::parse_track(&track_text).map_err(|error| error.to_string())?;
    let car = car_file::parse_car(&car_text).map_err(|error| error.to_string())?;
    let circuit = Circuit::unpractised(Arc::new(track), &car);
    Ok(Ring { files: files(&track_text, &car_text, FileHash(0))?, circuit, marks: Marks::NONE, has_rules: false })
}

/// Seven opponents and two people. The first one begins in the middle, turns into the cars beside it on the way to the
/// first bend, runs into the wall, is put back twice and stands in the way for a while, and leaves. The second one begins
/// last, and stays where it ends up until the others are home. So there are queues, blows, places to look for and a finish.
fn races() -> Result<Vec<Driven>, String> {
    let (usual, quicker) = (oval(false)?, oval(true)?);
    std::thread::scope(|scope| {
        let races: Vec<_> = [(&usual, 1, Tyres::Warm), (&usual, 2, Tyres::Cold), (&quicker, 3, Tyres::Warm)]
            .into_iter()
            .map(|(ring, seed, tyres)| scope.spawn(move || race(ring, seed, tyres, None)))
            .collect();
        races.into_iter().map(|race| race.join().unwrap_or(Err(String::from("a race panicked")))).collect()
    })
}

/// With somewhere to count into, the rules are on: how many ticks somebody was
/// see-through, was shown a flag, and wasn't steered.
fn race(ring: &Ring, seed: u64, tyres: Tyres, mut judged: Option<&mut [u64; 3]>) -> Result<Driven, String> {
    let mut places = vec![Place::Person(ring.files.car.clone()), Place::Empty];
    places.extend(racecraft::field_of(80.0, 7, seed).iter().map(|share| Place::Driver(*share)));
    places.push(Place::Person(ring.files.car.clone()));
    let grid = vec![2, 3, 4, 0, 5, 6, 7, 8, 9];
    let circuit = ring.files.clone();
    let header = Header { circuit, places, grid, laps: 2, tyres, seed, program: String::new() };
    let has_rules = judged.is_some();
    let driven = drive_by(ring, &header, has_rules, |contest| {
        let time = contest.field().time();
        if let (Some([through, flags, stalls]), Some(stewards)) = (&mut judged, contest.field().stewards()) {
            let count = contest.race().count();
            *through += (0..count).any(|place| stewards.is_see_through(place)) as u64;
            *stalls += (0..count).any(|place| stewards.reasons(place).is_not_driven) as u64;
            *flags += (0..count).any(|place| stewards.flag(place) != Flag::None) as u64;
        }
        let input = |throttle: f64| ControlInput { throttle, aids: Aids::ALL, ..ControlInput::NONE };
        let steering = match time {
            4_000..5_500 => 0.2,
            5_500..7_000 => -0.2,
            _ => 0.0,
        };
        let first = Order {
            input: ControlInput { steering, ..input(if (time / 10_000) % 2 == 0 { 1.0 } else { 0.0 }) },
            wish: match time {
                15_000 | 28_000 => Wish::PutBack,
                50_000 => Wish::Leave,
                _ => Wish::None,
            },
        };
        let second = Order {
            input: input(if time < 10_000 { 0.6 } else { 0.0 }),
            wish: match time {
                20_000..20_400 if has_rules => Wish::Unsteered,
                130_000 => Wish::Leave,
                _ => Wish::None,
            },
        };
        vec![first, second]
    })?;
    if !has_rules {
        play_back(ring, &driven.bytes)?;
    }
    Ok(driven)
}

fn digest(races: &[Driven]) -> u64 {
    let mut digest = Digest::new();
    races.iter().flat_map(|race| &race.hashes).for_each(|hash| digest.add(*hash));
    digest.value()
}

/// `races hashes [judged]`: with the rules off, or the first of the races with them on.
pub fn hashes(words: &[String]) -> Result<(), String> {
    let races = if words.first().is_some_and(|word| word == "judged") {
        let mut told = [0; 3];
        let driven = race(&oval(false)?, 1, Tyres::Warm, Some(&mut told))?;
        if told.contains(&0) {
            return Err(format!("change simlab/race/src/rules.rs until its race has it all: {told:?} ticks see-through, with a flag and not steered"));
        }
        let ruled = driven.contest.field().stewards().map_or(0, |stewards| stewards.rulings().len());
        println!("{told:?} ticks somebody was see-through, was shown a flag, and wasn't steered, and {ruled} rulings");
        vec![driven]
    } else {
        races()?
    };
    for (race, driven) in races.iter().enumerate() {
        for (second, hash) in driven.hashes.iter().enumerate() {
            println!("{race} {second:4} {hash:016x}");
        }
    }
    Ok(())
}

pub fn rules(words: &[String]) -> Result<(), String> {
    let races = races()?;
    // They would miss what they don't touch.
    for driven in &races {
        let runners = driven.contest.field().runners();
        let has_finished = runners.iter().filter(|runner| matches!(runner.fate(), Fate::Finished(_))).count();
        if driven.returns < 2 || has_finished < 5 || driven.blows == 0 {
            return Err(format!(
                "change simlab/race/src/rules.rs until its races have it all: {} came back, {has_finished} finished, {} blows",
                driven.returns, driven.blows
            ));
        }
    }
    let now = digest(&races);
    match words.first().map(|word| word.as_str()) {
        Some("check") if now == RULES => {
            println!("races: the opponents and the rules are as before, and RULES is {now:016x}");
            Ok(())
        }
        Some("check") => Err(format!(
            "FAILED: opponents, rules or physics have changed. RULES is {RULES:016x}, and would be {now:016x}.\n\
             Run `races rules write` and commit what it writes. Older recordings of races can't be played then."
        )),
        Some("write") => {
            let mut text = String::new();
            for line in read(SOURCE)?.lines() {
                if line.starts_with(LINE) {
                    text.push_str(&format!("{LINE}0x{now:016x};\n"));
                } else {
                    text.push_str(&format!("{line}\n"));
                }
            }
            std::fs::write(SOURCE, text).map_err(|error| format!("{SOURCE}: {error}"))
        }
        _ => Err(String::from("see src/main.rs")),
    }
}
