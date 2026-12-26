//! The one list of the cars that the player can choose.
//!
//! To add a car, put its file into `content/cars` and a line here. A name in its file wouldn't do: it would change the
//! file's number, and with that all best times.

/// A car that comes with the game.
pub struct Car {
    /// Its file's name without the ending, which is also its name in the settings and that of its folders.
    pub file: &'static str,
    pub name: &'static str,
    /// A sentence for who chooses.
    pub about: &'static str,
}

pub const CARS: [Car; 2] = [
    Car { file: "roadster", name: "Roadster", about: "Light and open, on road tyres. It slides early, and is easy to catch." },
    Car { file: "gt3", name: "GT3", about: "A racing car on slicks. The faster it goes, the harder its wing presses it down." },
];

/// For the row of `Setting::Car`.
pub(super) const FILES: [&str; 2] = [CARS[0].file, CARS[1].file];
pub(super) const NAMES: [&str; 2] = [CARS[0].name, CARS[1].name];
