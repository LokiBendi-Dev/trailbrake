//! Whose car somebody watches, and what comes after it.

use super::{Car, Moment};

/// So long the picture stays where a car was that has gone, in s.
const WAIT: f64 = 3.0;
/// For this long it isn't even missed, in s, since the news of it may only be late.
const LATE: f64 = 0.1;

/// It stays with one car until somebody chooses another one, or until that has gone.
#[derive(Clone, Debug, Default)]
pub struct Watched {
    /// As it was last seen.
    car: Option<Car>,
    rival: Option<usize>,
    /// Its place among those who were there.
    place: usize,
    /// How long it has been missing.
    gone: f64,
}

impl Watched {
    pub fn new() -> Watched {
        Watched::default()
    }

    /// `None` until there was a car.
    pub fn car(&self) -> Option<&Car> {
        self.car.as_ref()
    }

    /// Whom it fights with.
    pub fn rival(&self) -> Option<usize> {
        self.rival
    }

    /// It isn't on the road, and the picture shows where it was.
    pub fn is_missing(&self) -> bool {
        self.gone > LATE
    }

    /// Once a frame. At first, it is the leader. `is_fight` if the picture shows two cars: then the one that is left comes
    /// after the one that has gone.
    pub fn look(&mut self, moment: &Moment, is_fight: bool, seconds: f64) {
        let number = self.car.map(|car| car.number);
        if let Some(car) = number.and_then(|number| moment.car(number)) {
            self.keep(*car, moment);
            return;
        }
        // Not a number is no time.
        self.gone += seconds.max(0.0);
        if number.is_some() && self.gone < WAIT {
            return;
        }
        let present = moment.present();
        let left = self.rival.filter(|rival| is_fight && present.contains(rival));
        // Those behind it have all come one place forward.
        let next = left.or(present.get(self.place).copied()).or(present.first().copied());
        if let Some(number) = next {
            self.choose(moment, number);
        }
    }

    fn keep(&mut self, car: Car, moment: &Moment) {
        self.rival = moment.rival(car.number, self.rival);
        self.place = moment.present().iter().position(|number| *number == car.number).unwrap_or(0);
        self.gone = 0.0;
        self.car = Some(car);
    }

    /// False if it isn't on the road.
    pub fn choose(&mut self, moment: &Moment, number: usize) -> bool {
        let Some(car) = moment.car(number) else { return false };
        if self.car.is_none_or(|before| before.number != number) {
            self.rival = None;
        }
        self.keep(*car, moment);
        true
    }

    /// From 0 on, the first one.
    pub fn choose_place(&mut self, moment: &Moment, place: usize) -> bool {
        match moment.present().get(place) {
            Some(number) => self.choose(moment, *number),
            None => false,
        }
    }

    /// The car behind this one, or with `is_ahead` the one ahead. After the last one comes the first one.
    pub fn choose_next(&mut self, moment: &Moment, is_ahead: bool) -> bool {
        let present = moment.present();
        if present.is_empty() {
            return false;
        }
        let number = self.car.map(|car| car.number);
        let count = present.len();
        let place = match (present.iter().position(|other| Some(*other) == number), is_ahead) {
            (Some(place), false) => (place + 1) % count,
            (Some(place), true) => (place + count - 1) % count,
            (None, false) => self.place % count,
            (None, true) => (self.place % count + count - 1) % count,
        };
        self.choose(moment, present[place])
    }
}
