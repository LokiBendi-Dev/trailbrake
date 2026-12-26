//! Trailbrake: loads a car and a track, opens the window and drives.
//!
//! Everything that is only for tests is an option, and `options.rs` lists them.

mod bodywork;
mod cameras;
mod captions;
mod cars;
mod files;
mod game;
mod loading;
mod looks;
mod measure;
mod nearby;
mod notice;
mod online;
mod options;
mod painter;
mod picture;
mod play;
mod racing;
mod recording;
mod rumble;
mod screens;
mod servers;
mod script;
mod sound;
mod stage;
mod standings;
mod statistics;
mod watching;
mod wheel;
mod worn;

use bodywork::Models;
use cars::COMMON;
use files::NewCar;
use options::{Options, Parsed, Task};
use session::NewTyres;
use settings::{Keeper, Opened, Setting, Values};
use std::io::Write;
use std::process::ExitCode;
use std::time::Instant;
use store::Store;

fn main() -> ExitCode {
    let began = Instant::now();
    let args: Vec<String> = std::env::args().collect();
    let options = match options::parse(&args) {
        Ok(Parsed::Play(options)) => options,
        Ok(Parsed::Help) => {
            say(options::USAGE);
            return ExitCode::SUCCESS;
        }
        Err(message) => return failed(&format!("{message}\n\n{}", options::USAGE)),
    };
    match started(&options, began) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => failed(&message),
    }
}

/// The files come before the window, so that a mistake in one is all that one sees.
fn started(options: &Options, began: Instant) -> Result<(), String> {
    let report = match &options.task {
        Task::Play => {
            let store = Store::new(options.data.clone());
            let mut opened = settled(options, &store);
            let (number, car) = first_car(options, &mut opened)?;
            play::play(options, number, car, track_of(options)?, store, opened, began)?
        }
        Task::Measure => measure::measure(options, standard_car(options)?, track_of(options)?)?,
        Task::Looks(folder) => looks::draw_all(options, standard_car(options)?, track_of(options)?, folder)?,
    };
    say(&report);
    Ok(())
}

fn track_of(options: &Options) -> Result<Option<files::Making<files::Built>>, String> {
    match &options.track {
        Some(path) => Ok(Some(loading::start(path, &options.images)?)),
        None => Ok(None),
    }
}

/// Whatever the player's settings say.
fn standard_car(options: &Options) -> Result<NewCar, String> {
    let number = options.first_car(&Values::standard());
    files::read_car(options.garage.path(number), &Models::new(&options.cars))
}

/// The car to begin with, and its number. If the one of the settings can't be read, that is no reason not to drive.
fn first_car(options: &Options, opened: &mut Opened) -> Result<(usize, NewCar), String> {
    let models = Models::new(&options.cars);
    let number = options.first_car(opened.settings.present());
    match files::read_car(options.garage.path(number), &models) {
        Ok(car) => Ok((number, car)),
        Err(message) if options.garage.given().is_none() && number != COMMON => {
            complain(&message);
            let text = format!("The {} can't be read, so this is the {}", options.garage.name(number), options.garage.name(COMMON));
            opened.complaint.get_or_insert(text);
            opened.settings.suppose(Setting::Car, COMMON as f64);
            Ok((COMMON, files::read_car(options.garage.path(COMMON), &models)?))
        }
        Err(message) => Err(message),
    }
}

/// The player's settings, and what the options change of them for this run.
fn settled(options: &Options, store: &Store) -> Opened {
    let mut opened = if options.data.is_none() && options.script.is_some() { Keeper::idle() } else { Keeper::open(store) };
    let is_off = [
        (Setting::Abs, !options.aids.has_abs),
        (Setting::TractionControl, !options.aids.has_traction_control),
        (Setting::Automatic, !options.is_automatic),
        (Setting::Fullscreen, options.window),
    ];
    for (setting, is_off) in is_off {
        if is_off {
            opened.settings.suppose(setting, 0.0);
        }
    }
    if options.new_tyres == NewTyres::Cold {
        opened.settings.suppose(Setting::NewTyres, 1.0);
    }
    if let Some(race) = &options.race {
        opened.settings.suppose(Setting::Opponents, race.opponents as f64);
        opened.settings.suppose(Setting::RaceLaps, race.laps as f64);
        opened.settings.suppose(Setting::Strength, race.strength as f64);
    }
    opened.settings.suppose_graphics(options.graphics);
    opened
}

/// `println!` would panic if nobody reads the output any more.
pub fn say(text: &str) {
    // A film has the standard output for itself. Little is said, so it does no harm to look each time.
    if std::env::args().any(|arg| arg == "--film") {
        let _ = writeln!(std::io::stderr(), "{text}");
    } else {
        let _ = writeln!(std::io::stdout(), "{text}");
    }
}

pub fn complain(text: &str) {
    let _ = writeln!(std::io::stderr(), "trailbrake: {text}");
}

fn failed(message: &str) -> ExitCode {
    complain(message);
    ExitCode::FAILURE
}
