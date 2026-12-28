//! Other starts for an exercise: the computer's driver drives there first, and that becomes the lead-in.

use crate::racing::{line_of, read};
use approach::{approach, NoWay, Way, Wish};
use driver::Origin;
use racecraft::Circuit;
use replay::CarFile;
use session::{ExerciseNow, Lesson, NoLesson, Shown};
use std::sync::Arc;
use track::Track;

/// Why there is no such start.
#[derive(Debug)]
pub enum Unmade {
    Way(NoWay),
    Lesson(NoLesson),
    File(String),
}

/// What it takes, as files and texts.
pub struct Ground {
    pub track: Track,
    pub track_path: String,
    /// The car's file without a setup, and its text with the one that the exercise has.
    pub car_path: String,
    pub car: String,
}

impl Ground {
    /// The present exercise, but with this speed at its start. It takes about a second, or some more if nobody has practised
    /// the car's line.
    pub fn at_speed(self, now: &ExerciseNow, speed: f64, is_wanted: impl Fn() -> bool) -> Result<Lesson, Unmade> {
        let car = car_file::parse_car(&self.car).map_err(|error| Unmade::File(error.to_string()))?;
        let track = Arc::new(self.track);
        let practised = || {
            let line = read(&line_of(&self.track_path, &self.car_path)).ok()?;
            let origin = Origin::of(&read(&self.track_path).ok()?, &read(&self.car_path).ok()?);
            Circuit::read(track.clone(), &car, &line, &origin).ok()
        };
        let circuit = practised().unwrap_or_else(|| Circuit::unpractised(track.clone(), &car));
        let start = &now.start;
        let wish = Wish {
            place: start.place.distance,
            offset: start.place.offset,
            speed,
            gear: Some(start.gear),
            length: now.length,
            treads: start.treads,
            aids: now.aids,
        };
        let found = match approach(&circuit, &car, &wish, &is_wanted) {
            // The gear of before may not suit another speed.
            Err(NoWay::Missed(_)) => approach(&circuit, &car, &Wish { gear: None, ..wish }, &is_wanted),
            found => found,
        };
        let Way { state, inputs, start, .. } = found.map_err(Unmade::Way)?;
        let shown = Shown { state, inputs: &inputs, start, length: now.length, is_automatic: now.is_automatic };
        Lesson::of_a_show(car, CarFile::new(&self.car), &*track, &shown).map_err(Unmade::Lesson)
    }
}
