//! Where a server drives: with one car for everybody, and on one track.

use crate::cars::Cars;
use crate::files::stem;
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

/// Where to go when a server names these. What the player has already stays if its name is right, since it may be a file of
/// their own, as on the server. And with another car nobody can tell whether a track of their own under another name is the
/// server's, so that is worth asking.
pub fn way_to(cars: &Cars, tracks: &Tracks, car: &str, track: &str, present: Place) -> Option<Place> {
    let has_car = cars.stem(present.car) == car;
    let new_car = if has_car { present.car } else { cars.named(car)? };
    let has_track = stem(tracks.path(present.track)) == track;
    let new_track = if has_track { Some(present.track) } else { tracks.named(track) };
    let own_track = Some(present.track).filter(|track| !has_car && !tracks.is_shipped(*track));
    Some(Place { car: new_car, track: new_track.or(own_track)? })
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

    #[test]
    fn what_the_player_has_may_be_the_servers() {
        let cars = Cars::new("content/cars", Some(String::from("mine/gt3.car")), Vec::new());
        let with = |own: &str| Tracks::new("content/tracks", Some(String::from(own)), true);
        let (raven, renamed) = (with("mine/rabenkamm.track"), with("mine/renamed.track"));
        let (own_car, own_track) = (cars.count() - 1, raven.count() - 1);
        let at = |car, track| Place { car, track };
        // The own file with the right name stays, and only the other one changes.
        assert!(way_to(&cars, &raven, "gt3", "rabenkamm", at(0, own_track)) == Some(at(1, own_track)));
        assert!(way_to(&cars, &raven, "gt3", "rabenkamm", at(own_car, 0)) == Some(at(own_car, 1)));
        // A renamed one is tried with the right car, but not again, and one of the game's never.
        assert!(way_to(&cars, &renamed, "gt3", "oval", at(0, own_track)) == Some(at(1, own_track)));
        assert!(way_to(&cars, &renamed, "gt3", "oval", at(1, own_track)).is_none());
        assert!(way_to(&cars, &renamed, "gt3", "oval", at(0, 0)).is_none());
        assert!(way_to(&cars, &renamed, "kart", "rabenkamm", at(0, 0)).is_none());
    }
}
