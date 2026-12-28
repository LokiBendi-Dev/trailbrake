//! Other starts for an exercise: the computer's driver drives there first, and that becomes the lead-in.

use crate::racing::{line_of, read};
use approach::{approach_in_any_gear, usual_at, NoWay, Way, Wish};
use coach::{Exercise, Tyres};
use driver::Origin;
use racecraft::Circuit;
use replay::CarFile;
use sim::Car;
use session::{ExerciseNow, Lesson, NoLesson, Shown};
use std::sync::Arc;
use tb_types::{Aids, KMH_PER_M_S};
use track::Track;

/// Of a piece in m, and as a share of the track. `exercise` refuses others too.
const SHORTEST: f64 = 20.0;
const MOST_ROUND: f64 = 0.75;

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

/// What an exercise has if its plan doesn't say it.
pub struct Usual {
    /// The car's file without a setup.
    pub bare_car: String,
    pub aids: Aids,
    pub is_automatic: bool,
    pub has_cold_tyres: bool,
}

/// Such as 51.4 m/s, for an agent.
fn told(speed: f64) -> String {
    format!("{speed:.1} m/s ({:.0} km/h)", speed * KMH_PER_M_S)
}

impl Ground {
    /// The start that an agent's plan wants. What can't be is said in words that help the agent to a better plan.
    pub fn of_plan(mut self, exercise: &Exercise, usual: &Usual, is_wanted: impl Fn() -> bool) -> Result<Lesson, String> {
        let coach::Start::Driven { place, offset, speed, gear, end } = &exercise.start else {
            return Err(String::from("this start is a piece of a lap"));
        };
        if let Some(setup) = &exercise.setup {
            let garage = car_file::parse_garage(&usual.bare_car).map_err(|error| error.to_string())?;
            self.car = car_file::with_setup(&usual.bare_car, &garage.fit(setup));
        }
        let (car, circuit) = self.circuit().map_err(|reason| format!("{reason:?}"))?;
        let round = circuit.track().info().length;
        if *place >= round || *end >= round {
            return Err(format!("the track is {round:.0} m long, so each place has to be less than that"));
        }
        let length = (end - place).rem_euclid(round);
        if !(SHORTEST..=MOST_ROUND * round).contains(&length) {
            let most = MOST_ROUND * round;
            return Err(format!("the end is {length:.0} m after the start, and it has to be from {SHORTEST:.0} to {most:.0} m"));
        }
        let has_cold_tyres = exercise.tyres.map_or(usual.has_cold_tyres, |tyres| tyres == Tyres::Cold);
        let aids = Aids {
            has_abs: exercise.has_abs.unwrap_or(usual.aids.has_abs),
            has_traction_control: exercise.has_traction_control.unwrap_or(usual.aids.has_traction_control),
        };
        let mut wish = Wish {
            place: *place,
            offset: 0.0,
            speed: 0.0,
            gear: *gear,
            length,
            treads: if has_cold_tyres { car.cold_tyres() } else { car.new_tyres() },
            aids,
        };
        let Some(own) = usual_at(&circuit, &car, &wish) else {
            return Err(String::from("the computer's driver doesn't get round this track with this car"));
        };
        wish.offset = offset.map_or(own.offset, |offset| offset.least);
        wish.speed = speed.map_or(own.speed, |speed| speed.least);
        let way = approach_in_any_gear(&circuit, &car, &wish, &is_wanted).map_err(|why| {
            let drives = format!("Its own way there is {} at {:.1} m, in gear {}.", told(own.speed), own.offset, own.gear);
            match why {
                NoWay::NoRoom => format!("The car would be off the road at an offset of {:.1} m. {drives}", wish.offset),
                NoWay::Missed(reached) => format!(
                    "The computer's driver gets there with {} at {:.1} m, and not with {} at {:.1} m. {drives}",
                    told(reached.speed),
                    reached.offset,
                    told(wish.speed),
                    wish.offset
                ),
                NoWay::Lost => format!("The computer's driver leaves the road on the way there or before the end. {drives}"),
                NoWay::GivenUp => String::from("Something newer came."),
            }
        })?;
        let is_automatic = exercise.is_automatic.unwrap_or(usual.is_automatic);
        self.lesson(car, &circuit, &way, length, is_automatic).map_err(|why| format!("That start can't be made: {why:?}"))
    }

    fn circuit(&self) -> Result<(Car, Circuit), Unmade> {
        let car = car_file::parse_car(&self.car).map_err(|error| Unmade::File(error.to_string()))?;
        let track = Arc::new(self.track.clone());
        let practised = || {
            let line = read(&line_of(&self.track_path, &self.car_path)).ok()?;
            let origin = Origin::of(&read(&self.track_path).ok()?, &read(&self.car_path).ok()?);
            Circuit::read(track.clone(), &car, &line, &origin).ok()
        };
        let circuit = practised().unwrap_or_else(|| Circuit::unpractised(track.clone(), &car));
        Ok((car, circuit))
    }

    fn lesson(&self, car: Car, circuit: &Circuit, way: &Way, length: f64, is_automatic: bool) -> Result<Lesson, Unmade> {
        let shown = Shown { state: way.state, inputs: &way.inputs, start: way.start, length, is_automatic };
        Lesson::of_a_show(car, CarFile::new(&self.car), circuit.track(), &shown).map_err(Unmade::Lesson)
    }

    /// The exercise `now`, but with this speed at its start. It takes about a second, or some more if nobody has practised
    /// the car's line.
    pub fn at_speed(self, now: &ExerciseNow, speed: f64, is_wanted: impl Fn() -> bool) -> Result<Lesson, Unmade> {
        let (car, circuit) = self.circuit()?;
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
        // The gear of before may not suit another speed.
        let way = approach_in_any_gear(&circuit, &car, &wish, &is_wanted).map_err(Unmade::Way)?;
        self.lesson(car, &circuit, &way, now.length, now.is_automatic)
    }
}
