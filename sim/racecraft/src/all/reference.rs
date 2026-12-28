//! The lap that the judge compares cars with that have none of their own yet: the opponents' line, at the limit of each
//! kind of car.

use driver::{Limits, Plan};
use race::{Race, Reference};
use sim::Car;

use super::circuit::Circuit;
use super::contest::Contest;

/// Slower than this in m/s, no plan drives.
const SLOWEST: f64 = 0.1;

impl Contest {
    pub fn reference(&self) -> Reference {
        self.circuit.reference(&self.race)
    }
}

impl Circuit {
    /// For the judge of a race on this track, also of one without the computer's drivers. Cars that differ only in their
    /// setup are of one kind. At each place the quickest of them counts, each with its own setup. The opponents' car always
    /// counts for its kind, as it comes with the game.
    pub fn reference(&self, race: &Race) -> Reference {
        let own = &self.car;
        // Those of each kind that aren't the same.
        let mut cars: Vec<Vec<&Car>> = Vec::new();
        let mut kinds = Vec::with_capacity(race.count());
        for place in 0..race.count() {
            // Nobody asks about an empty place.
            let car = race.car(place).unwrap_or(own);
            let known = cars.iter().position(|others| car_file::is_same_but_for_setup(car, others[0]));
            let kind = known.unwrap_or(cars.len());
            if known.is_none() {
                cars.push(vec![if car_file::is_same_but_for_setup(car, own) { own } else { car }]);
            }
            if !cars[kind].contains(&car) {
                cars[kind].push(car);
            }
            kinds.push(kind);
        }
        Reference { times: cars.iter().map(|cars| self.quickest(cars, race.pieces())).collect(), kinds }
    }
}

impl Circuit {
    /// For each piece, the time of the car that is quickest there.
    fn quickest(&self, cars: &[&Car], pieces: usize) -> Vec<f64> {
        let mut least = vec![f64::INFINITY; pieces];
        for car in cars {
            for (least, time) in least.iter_mut().zip(self.times(car, pieces)) {
                *least = least.min(time);
            }
        }
        least
    }

    /// How long a car needs for each of so many equal pieces of the lap in s, on the line and with the grip of its file.
    fn times(&self, car: &Car, pieces: usize) -> Vec<f64> {
        let marks = Plan::along(&self.course, &Limits::of(car), &self.line.offsets, 1.0).marks;
        // When it comes to each mark, and to the line again.
        let mut since = vec![0.0; marks.len() + 1];
        for (i, mark) in marks.iter().enumerate() {
            let next = marks[(i + 1) % marks.len()].speed;
            since[i + 1] = since[i] + 2.0 * mark.spacing / (mark.speed + next).max(2.0 * SLOWEST);
        }
        let at = |piece: usize| {
            let place = piece as f64 / pieces as f64 * marks.len() as f64;
            let mark = (place as usize).min(marks.len() - 1);
            math::blend(since[mark], since[mark + 1], place - mark as f64)
        };
        (0..pieces).map(|piece| at(piece + 1) - at(piece)).collect()
    }
}
