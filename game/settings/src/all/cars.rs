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

pub const CARS: [Car; 3] = [
    Car { file: "roadster", name: "Roadster", about: "Light and open, on road tyres. It slides early, and is easy to catch." },
    Car { file: "gt3", name: "GT3", about: "A racing car on slicks. The faster it goes, the harder its wing presses it down." },
    Car { file: "touring", name: "Touring Car", about: "Its front wheels do the driving. It never slides under power: lift to turn it in." },
];

/// What the player calls the car whose file has this name, without the ending. Any other file is called by its own
/// name, but one of the player's own that has the name of one of these can't be told apart here.
pub fn name_of_car(file: &str) -> &str {
    CARS.iter().find(|car| car.file == file).map_or(file, |car| car.name)
}

/// For the row of `Setting::Car`.
pub(super) const FILES: [&str; 3] = [CARS[0].file, CARS[1].file, CARS[2].file];
pub(super) const NAMES: [&str; 3] = [CARS[0].name, CARS[1].name, CARS[2].name];
