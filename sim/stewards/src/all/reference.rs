//! How long each kind of car needs for the lap at its best, which somebody else has worked out.

use super::MOST_CARS;

/// About as long is a piece of the track, in m.
const PIECE: f64 = 20.0;

/// So many pieces of the same length a track of `length` m has.
pub fn pieces(length: f64) -> usize {
    ((length / PIECE) as usize).clamp(1, 10_000)
}

/// Whoever was off the road is compared with this, and with the least clean times once the car has a clean lap.
#[derive(Clone, Debug, PartialEq)]
pub struct Reference {
    /// For each kind of car, how long it needs for each of the `pieces` in s, from the line on.
    pub times: Vec<Vec<f64>>,
    /// Which of these each car is.
    pub kinds: Vec<usize>,
}

impl Reference {
    /// Whether these can be the times of so many cars on a track of this length.
    pub fn fits(&self, length: f64, cars: usize) -> bool {
        let Reference { times, kinds } = self;
        times.len() <= MOST_CARS
            && times.iter().all(|times| times.len() == pieces(length) && times.iter().all(|time| *time > 0.0 && time.is_finite()))
            && kinds.len() == cars
            && kinds.iter().all(|kind| *kind < times.len())
    }
}
