//! Races without a picture. Run it at the top of the repository.
//!
//!     races car NAME ...                  any of the following with the car `content/cars/NAME.car`, for all, on the
//!                                         Falkenbruchring. With `NAME@TRACK`, on another track that it has practised.
//!                                         `hashes` and `rules` have cars and a track of their own
//!     races whole CARS LAPS SEED [FILE]   a race from the grid to the end, with a person who doesn't look out for others.
//!                                         It is recorded, into the file if there is one, and has to play back.
//!     races play FILE                     such a file, or one of the game's
//!     races check                         some short races, whose results have to make sense
//!     races hashes [judged]               what two compilers or two systems have to agree on. `judged` is a race with the
//!                                         rules on
//!     races rules check|write             whether opponents and rules are as before; `write` puts what they are now into
//!                                         `racecraft::RULES`, and older recordings of races can't be played any more
//!     races limits RACES LAPS SEED... [trace]
//!                                         twelve cars against the limits of docs/M4-OPPONENTS.md. One is a stranger, who
//!                                         drives otherwise and doesn't look to the side. With several seeds, so many races
//!                                         from each are judged together. `trace` tells of each contact
//!     races starts [COUNT]                whether opponents get away from the grid as a person at full throttle does, and
//!                                         how many places they lose to an attacker by the third bend, over so many starts
//!     races chase RACES                   whether a car whose own lap is 3% quicker gets past another one
//!     races rude [COUNT] [trace]          one that brakes hard, stands on the line, comes the wrong way, and weaves. `trace`
//!                                         tells of each hit
//!     races slope                         whether an opponent keeps off one that brakes hard ahead of it, on the level, downhill
//!                                         and uphill
//!     races judge [--few]                 the judge of `sim/stewards` against drivers who are to blame, and against traps in
//!                                         which nobody is, by the limits of docs/RACE-RULES.md
//!     races judged FILE...                what the judge says of recorded races
//!     races stalls [COUNT]                what somebody wins who fakes a stalled connection, over so many races
//!     races ticks                         how long a tick with twelve cars takes, with the rules off and on, if the computer has
//!                                         nothing else to do

mod attacker;
mod judge;
mod limits;
mod rude;
mod rules;
mod slope;
mod stalls;
mod starts;
mod watch;
mod whole;

fn main() -> std::process::ExitCode {
    let mut words: Vec<String> = std::env::args().skip(1).collect();
    let mut car = String::from("roadster");
    let mut has_car = false;
    if words.first().is_some_and(|word| word == "car") && words.len() > 1 {
        car = words[1].clone();
        words.drain(..2);
        has_car = true;
    }
    let done = match words.first().map(|word| word.as_str()) {
        Some("whole") => whole::whole(&car, &words[1..]),
        Some("play") => whole::play(&car, &words[1..]),
        Some("chase") => rude::chase(&car, &words[1..]),
        Some("starts") => starts::starts(&car, &words[1..]),
        Some("rude") => rude::rude(&car, &words[1..]),
        Some("slope") => slope::slope(&car),
        Some("judge") => judge::judge(&car, &words[1..]),
        Some("judged") => judge::judged(&car, &words[1..]),
        Some("stalls") => stalls::stalls(&car, &words[1..]),
        Some("ticks") => limits::ticks(&car),
        Some("limits") => limits::limits(&car, &words[1..]),
        Some("check") => whole::check(&car),
        Some("hashes" | "rules") if has_car => Err(String::from("`hashes` and `rules` have cars of their own")),
        Some("hashes") => rules::hashes(&words[1..]),
        Some("rules") => rules::rules(&words[1..]),
        _ => Err(String::from("see src/main.rs")),
    };
    match done {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("races: {message}");
            std::process::ExitCode::FAILURE
        }
    }
}
