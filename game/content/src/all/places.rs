//! Where a server drives: with one car for everybody, and on one track.

use crate::cars::Cars;
use crate::tracks::Tracks;
use settings::{name_of_car, name_of_track};

/// A car and a track by their numbers in `Cars` and `Tracks`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub car: usize,
    pub track: usize,
}

/// The one that a server means by these names, or what of it this game doesn't have.
pub fn place_of(cars: &Cars, tracks: &Tracks, car: &str, track: &str) -> Result<Place, String> {
    match (cars.named(car), tracks.named(track)) {
        (Some(car), Some(track)) => Ok(Place { car, track }),
        (None, Some(_)) => Err(String::from(name_of_car(car))),
        (Some(_), None) => Err(String::from(name_of_track(track))),
        (None, None) => Err(format!("{} and {}", name_of_car(car), name_of_track(track))),
    }
}

/// For the player.
pub fn told(car: &str, track: &str) -> String {
    format!("Everybody drives the {} on the track {} there", name_of_car(car), name_of_track(track))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_needs_its_car_and_its_track() {
        let cars = Cars::new("content/cars", Some(String::from("mine/gt3.car")), Vec::new());
        // The player has a file of their own with each of these names.
        let tracks = Tracks::new("content/tracks", Some(String::from("mine/rabenkamm.track")), true);
        let of = |car, track| place_of(&cars, &tracks, car, track);
        assert!(of("gt3", "rabenkamm") == Ok(Place { car: 1, track: 1 }));
        assert!(of("kart", "rabenkamm") == Err(String::from("kart")) && of("gt3", "oval") == Err(String::from("oval")));
        assert!(of("kart", "oval") == Err(String::from("kart and oval")));
        // It can also be one that only the command line names, as on a server with a track of its own.
        let own = Tracks::new("content/tracks", Some(String::from("mine/oval.track")), false);
        assert!(place_of(&cars, &own, "gt3", "oval") == Ok(Place { car: 1, track: own.count() - 1 }));
        assert!(told("gt3", "rabenkamm") == "Everybody drives the GT3 on the track Rabenkamm there");
    }
}
