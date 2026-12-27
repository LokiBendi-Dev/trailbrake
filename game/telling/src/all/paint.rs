//! The paint of the other cars, on the road, on the map and beside their names.

use view::Livery;

/// The paint of the other cars, in linear light and by their number. None is close to the player's orange, and there is one
/// for each car of a race, since on a server the player may have any number.
const LIVERIES: [[f32; 3]; 12] = [
    [0.020, 0.090, 0.500],
    [0.600, 0.016, 0.020],
    [0.740, 0.740, 0.720],
    [0.010, 0.170, 0.060],
    [0.780, 0.560, 0.020],
    [0.022, 0.022, 0.026],
    [0.090, 0.420, 0.640],
    [0.200, 0.030, 0.260],
    [0.300, 0.310, 0.330],
    [0.330, 0.560, 0.050],
    [0.620, 0.120, 0.260],
    [0.180, 0.080, 0.030],
];

/// Of the opponent with this number, which keeps it for the race.
pub fn livery(number: usize) -> Livery {
    view::plain(colour(number))
}

/// The main one of its livery, for a dot or beside its name.
pub fn colour(number: usize) -> [f32; 3] {
    LIVERIES[number % LIVERIES.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On a server the player may have any number, so each car of a full race has a paint of its own.
    #[test]
    fn no_two_cars_have_the_same_paint() {
        for one in 0..LIVERIES.len() {
            for two in 0..one {
                let apart: f32 = (0..3).map(|i| (colour(one)[i] - colour(two)[i]).abs()).sum();
                assert!(apart > 0.1, "{one} and {two}");
            }
        }
    }
}
