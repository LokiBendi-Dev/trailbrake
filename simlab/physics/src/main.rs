//! Says whether the car still drives as it did when the players' best laps were driven.
//!
//!     physics check       drives the reference drives, and fails if they aren't those of drives.txt
//!     physics rounding    after a change that only rounds in another way: writes drives.txt
//!     physics rules       after one of nothing but which laps count: writes drives.txt, or refuses if more has changed.
//!                         The players keep their best times
//!     physics driving     after one that changes how a car drives, or how laps are timed: also writes `sim::PHYSICS`,
//!                         so that the players' tables begin again
//!
//! Run it at the top of the repository. The car and the track are its own, so that better ones for the game change
//! nothing here: a lap knows its car and its track besides. What two compilers or two systems make of the drives has to
//! be the same too.

use drives::Seen;
use std::process::ExitCode;

const CAR: &str = "simlab/physics/reference.car";
const TRACK: &str = "simlab/physics/reference.track";
const DRIVES: &str = "simlab/physics/drives.txt";
const PHYSICS: &str = "sim/sim/src/all/physics.rs";
const LINE: &str = "pub const PHYSICS: u64 = ";

/// Before the digest of all but which laps count.
const DRIVING: &str = "driving ";

const USAGE: &str = "usage: physics check | rounding | rules | driving";

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().collect();
    let word = if words.len() == 2 { words[1].as_str() } else { "" };
    if !matches!(word, "check" | "rounding" | "rules" | "driving") {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    match run(word) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("physics: {message}");
            ExitCode::from(2)
        }
    }
}

fn read(path: &str) -> Result<String, String> {
    // Git may have made the ends of the lines those of Windows.
    std::fs::read_to_string(path).map(|text| text.replace('\r', "")).map_err(|error| format!("{path}: {error}"))
}

fn write(path: &str, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|error| format!("{path}: {error}"))
}

fn run(word: &str) -> Result<bool, String> {
    let text = read(CAR)?;
    let car = car_file::parse_car(&text).map_err(|error| format!("{CAR}: {error}"))?;
    let front = drives::front_driven(&text).map_err(|error| format!("{CAR} with driven front wheels: {error}"))?;
    let track = track::parse_track(&read(TRACK)?).map_err(|error| format!("{TRACK}: {error}"))?;
    let result = drives::all(&car, &front, &track);
    let mut now = format!("digest {:016x}\n{DRIVING}{:016x}\n", result.digest, result.driving);
    for figure in &result.figures {
        now.push_str(figure);
        now.push('\n');
    }
    let is_same = word != "check" || check(&now)?;
    if !has_seen_all(&result.seen) | !has_seen_front(&result.seen_in_front) {
        println!("Change simlab/physics/drives until they have it all, since they would miss what they don't touch.");
        return Ok(false);
    }
    match word {
        "check" => Ok(is_same),
        "rules" if !is_driven_alike(&read(DRIVES)?, &now) => {
            println!("FAILED physics: more has changed than which laps count, so `physics rules` writes nothing.");
            Ok(false)
        }
        "rounding" | "rules" => write(DRIVES, &now).map(|_| true),
        _ => {
            write(PHYSICS, &with_number(&read(PHYSICS)?, result.digest)?)?;
            write(DRIVES, &now).map(|_| true)
        }
    }
}

/// Whether the cars go where they went, and laps take as long.
fn is_driven_alike(before: &str, now: &str) -> bool {
    let line = |text: &str| text.lines().find(|line| line.starts_with(DRIVING)).map(String::from);
    line(before).is_some() && line(before) == line(now)
}

fn check(now: &str) -> Result<bool, String> {
    let before = read(DRIVES)?;
    if before == now {
        println!("physics: the reference drives are as before, and PHYSICS is {:016x}", sim::PHYSICS);
        return Ok(true);
    }
    println!("FAILED physics: the reference drives have changed. Before:\n{before}Now:\n{now}");
    if is_driven_alike(&before, now) {
        println!("Only which laps count is new. If that is meant, run `physics rules`: the players keep their best times.");
        return Ok(false);
    }
    println!("If only the rounding is new, run `physics rounding`. If a car drives differently, or laps are timed");
    println!("differently, run `physics driving`: the players' best times then begin again. Commit what it writes.");
    Ok(false)
}

/// The source with another number in the line of the constant.
fn with_number(source: &str, number: u64) -> Result<String, String> {
    let mut changed = 0;
    let mut text = String::new();
    for line in source.lines() {
        if line.starts_with(LINE) {
            changed += 1;
            let part = |shift: u32| (number >> shift) & 0xffff;
            text.push_str(&format!("{LINE}0x{:04x}_{:04x}_{:04x}_{:04x};", part(48), part(32), part(16), part(0)));
        } else {
            text.push_str(line);
        }
        text.push('\n');
    }
    if changed == 1 { Ok(text) } else { Err(format!("{PHYSICS} has {changed} lines with PHYSICS")) }
}

/// The drives would notice nothing about what they never come across.
fn has_seen_all(seen: &Seen) -> bool {
    let has_all = has_seen("the drives", &[
        ("ticks of a wheel on a kerb", seen.kerb, 2000),
        ("ticks with a kerb and no asphalt, on a valid lap", seen.only_kerb, 200),
        ("ticks of a wheel on grass", seen.grass, 2000),
        ("ticks of a wheel on gravel", seen.gravel, 2000),
        ("ticks of a wheel on run-off", seen.run_off, 200),
        ("ticks going backward", seen.backward, 2000),
        ("ticks with ABS at work", seen.abs, 2000),
        ("ticks with traction control at work", seen.traction, 2000),
        ("hits against a wall", seen.blows, 2),
        ("hits against a wall beside the asphalt, on a lap", seen.street_blows, 2),
        ("shifts up", seen.shifts_up, 10),
        ("shifts down", seen.shifts_down, 10),
        ("valid laps", seen.valid, 2),
        ("invalid laps", seen.invalid, 1),
    ]);
    has_all & has_no_fault(seen)
}

/// What depends on the driven axle.
fn has_seen_front(seen: &Seen) -> bool {
    let has_all = has_seen("those with driven front wheels", &[
        ("ticks going backward", seen.backward, 2000),
        ("ticks with ABS at work", seen.abs, 2000),
        ("ticks with traction control at work", seen.traction, 2000),
        ("shifts up", seen.shifts_up, 10),
        ("shifts down", seen.shifts_down, 10),
    ]);
    has_all & has_no_fault(seen)
}

fn has_seen(drives: &str, wanted: &[(&str, u32, u32)]) -> bool {
    let mut has_all = true;
    for (name, count, least) in wanted {
        if count < least {
            println!("FAILED physics: {drives} have only {count} {name}, and need {least}");
            has_all = false;
        }
    }
    has_all
}

fn has_no_fault(seen: &Seen) -> bool {
    if seen.faults > 0 {
        println!("FAILED physics: {} of the drives ended with a fault", seen.faults);
    }
    seen.faults == 0
}
