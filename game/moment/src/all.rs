//! All that a frame shows of a race to somebody who watches it, and whose car they watch.
//!
//! Cameras go only by a `Moment` and never by where it comes from: a race on this computer, or one on a server. Nothing here
//! reads a clock.

mod gaps;
#[cfg(test)]
mod tests;
mod watched;

use math::{clamp, Vec3, FORWARD};
use tb_types::{LapTimes, Snapshot, SurfaceKind};

pub use gaps::Gaps;
pub use watched::Watched;

/// One car that is on the road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Car {
    /// It stays the same as long as the car is there.
    pub number: usize,
    /// From the same two ticks for all cars. Across two epochs, the car is at `latest`.
    pub previous: Snapshot,
    pub latest: Snapshot,
    /// From 0, where one doesn't see it, to 1.
    pub solid: f64,
    /// `None` if nobody times it here.
    pub laps: Option<LapTimes>,
}

/// All cars at one time.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// In no order.
    pub cars: Vec<Car>,
    /// The numbers from the first to the last. It may have some that aren't on the road, and lack some that are.
    pub order: Vec<usize>,
    /// Where between their two ticks the cars are, from 0 to 1.
    pub share: f64,
}

/// A car fights with one that is no further away than the first of these when it begins, and than the second later, in m.
const CLOSE: f64 = 40.0;
const APART: f64 = 60.0;
/// Another car takes the place of the one in the fight only if it is so much closer.
const CLOSER: f64 = 0.6;

impl Car {
    pub fn place(&self, share: f64) -> Vec3 {
        if self.previous.epoch == self.latest.epoch {
            self.previous.body.position.blend(self.latest.body.position, clamp(share, 0.0, 1.0))
        } else {
            self.latest.body.position
        }
    }

    /// It stands on the ground, and none of its wheels is over the track, as in the rules for laps.
    pub fn is_off(&self) -> bool {
        let wheels = &self.latest.wheels;
        wheels.iter().any(|wheel| wheel.is_touching())
            && wheels.iter().all(|wheel| !matches!(wheel.surface, SurfaceKind::Asphalt | SurfaceKind::Kerb))
    }

    fn heading(&self) -> Vec3 {
        self.latest.body.orientation.rotate(FORWARD)
    }
}

impl Moment {
    /// `None` if it isn't on the road.
    pub fn car(&self, number: usize) -> Option<&Car> {
        self.cars.iter().find(|car| car.number == number)
    }

    /// Everybody who is on the road, from the first to the last. Those without a place come after the others.
    pub fn present(&self) -> Vec<usize> {
        let mut present: Vec<usize> = Vec::with_capacity(self.cars.len());
        for number in &self.order {
            if self.car(*number).is_some() && !present.contains(number) {
                present.push(*number);
            }
        }
        let mut rest: Vec<usize> = self.cars.iter().map(|car| car.number).filter(|number| !present.contains(number)).collect();
        rest.sort_unstable();
        present.extend(rest);
        present
    }

    /// Whom this car fights with: the nearest one that goes the same way. It stays with `before` as long as that one is
    /// about as near.
    pub fn rival(&self, number: usize, before: Option<usize>) -> Option<usize> {
        let own = self.car(number)?;
        let at = own.place(self.share);
        let away = |car: &Car| (car.place(self.share) - at).length();
        let mut best: Option<(usize, f64)> = None;
        for car in &self.cars {
            let distance = away(car);
            let is_with = car.number != number && distance <= CLOSE && car.heading().dot(own.heading()) > 0.0;
            if is_with && best.is_none_or(|(_, least)| distance < least) {
                best = Some((car.number, distance));
            }
        }
        let before = before.filter(|before| *before != number).and_then(|before| self.car(before));
        match (before.map(|car| (car.number, away(car))), best) {
            (Some((old, distance)), Some((_, least))) if distance <= APART && !(least < CLOSER * distance) => Some(old),
            (Some((old, distance)), None) if distance <= APART => Some(old),
            (_, best) => best.map(|(number, _)| number),
        }
    }
}
