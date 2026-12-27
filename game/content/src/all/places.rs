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

/// The one that a server means by these names, as far as it comes with the game or is named by the command line. Or what of
/// it this game doesn't have.
pub fn place_of(cars: &Cars, tracks: &Tracks, car: &str, track: &str) -> Result<Place, String> {
    match (cars.named(car), tracks.named(track)) {
        (Some(car), Some(track)) => Ok(Place { car, track }),
        (None, Some(_)) => Err(String::from(name_of_car(car))),
        (Some(_), None) => Err(String::from(name_of_track(track))),
        (None, None) => Err(format!("{} and {}", name_of_car(car), name_of_track(track))),
    }
}

/// The one whose files are the server's, by the `content` that it has told. `content_of` is the one of `wire`. Only that can
/// tell: a file of the player's own may have the name of another one, and the server's may be there under another name. Of
/// two that are the same, the `present` one stays.
pub fn same_place(
    cars: &Cars,
    tracks: &Tracks,
    present: Place,
    content: u64,
    content_of: impl Fn(&str, &str) -> u64,
    read: impl Fn(&str) -> Result<String, String>,
) -> Option<Place> {
    // One that can't be read is none that could be the server's.
    let car_texts: Vec<Option<String>> = (0..cars.count()).map(|car| read(cars.path(car)).ok()).collect();
    for track in [present.track].into_iter().chain(0..tracks.count()) {
        let Ok(track_text) = read(tracks.path(track)) else { continue };
        let is_same = |text: &Option<String>| text.as_ref().is_some_and(|text| content_of(text, &track_text) == content);
        if car_texts.get(present.car).is_some_and(is_same) {
            return Some(Place { car: present.car, track });
        }
        if let Some(car) = car_texts.iter().position(is_same) {
            return Some(Place { car, track });
        }
    }
    None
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

    /// The files here are their paths, except for those that are missing or the same as another one.
    #[test]
    fn the_content_tells_which_files_are_the_servers() {
        let given = |path: &str| Some(String::from(path));
        let cars = Cars::new("content/cars", given("mine/gt3.car"), vec![String::from("mine/fast.car"), String::from("mine/copy.car")]);
        let tracks = Tracks::new("content/tracks", given("mine/renamed.track"), true);
        let read = |path: &str| match path {
            "content/cars/touring.car" => Err(String::from("missing")),
            "mine/copy.car" => Ok(String::from("content/cars/gt3.car")),
            "mine/renamed.track" => Ok(String::from("oval")),
            _ => Ok(String::from(path)),
        };
        let content_of = |car: &str, track: &str| (car.bytes().chain([0]).chain(track.bytes())).fold(7, |sum: u64, byte| {
            sum.wrapping_mul(1_000_003) ^ byte as u64
        });
        let from = |present: usize, car: &str, track: &str| {
            same_place(&cars, &tracks, Place { car: present, track: 0 }, content_of(car, track), content_of, read)
        };
        let of = |car: &str, track: &str| from(0, car, track);
        let (own, fast, copy, renamed) = (cars.count() - 3, cars.count() - 2, cars.count() - 1, tracks.count() - 1);
        let (gt3, raven) = ("content/cars/gt3.car", "content/tracks/rabenkamm.track");
        assert!(of(gt3, raven) == Some(Place { car: 1, track: 1 }));
        assert!(from(copy, gt3, raven) == Some(Place { car: copy, track: 1 }));
        assert!(of("mine/gt3.car", raven) == Some(Place { car: own, track: 1 }));
        assert!(of("mine/fast.car", "oval") == Some(Place { car: fast, track: renamed }));
        assert!(of("content/cars/touring.car", raven).is_none() && of("changed", raven).is_none());
    }
}
