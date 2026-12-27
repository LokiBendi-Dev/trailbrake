//! Who is in the way or goes the wrong way, and who is see-through.

use super::sum::Sum;
use super::{since, Seen, Stewards, MOST_CARS};

/// In m/s, below which a car goes the wrong way, and above which it goes the right way again.
const WRONG: f64 = -3.0;
const RIGHT: f64 = 1.0;
/// Slower than this share of what others drive there is in the way, or than so many m/s where nobody has driven yet.
const SLOW: f64 = 0.35;
const CREEPS: f64 = 5.0;
/// In ticks: until it is told, until yellow is shown, and until the car is see-through.
const TOLD: u64 = 500;
const WRONG_LONG: u64 = 2_000;
const SLOW_LONG: u64 = 5_000;
/// Yellow and "in the way" end once a car has driven normally for so long. Yellow is shown from so long after the start on,
/// and after the car was put back, since it has to get going first.
const NORMAL: u64 = 1_000;
const EARLY: u64 = 20_000;
const STARTS: u64 = 5_000;
/// See-through for the second hit, and for each further one.
const SECOND: u64 = 30_000;
const FURTHER: u64 = 60_000;
/// As for a car that is put back: nobody is nearer than this in m, and nobody gets that near within so many s. Who has
/// waited for so many ticks only needs the first.
const ROOM: f64 = 8.0;
const TIME: f64 = 4.0;
const PATIENCE: u64 = 5_000;

/// Why a car is see-through.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reasons {
    pub goes_wrong_way: bool,
    pub is_in_the_way: bool,
    /// Nobody steers it.
    pub is_not_driven: bool,
    pub drove_into_others: bool,
}

impl Reasons {
    pub fn any(&self) -> bool {
        self.goes_wrong_way || self.is_in_the_way || self.is_not_driven || self.drove_into_others
    }
}

#[derive(Clone, Copy, Debug)]
enum State {
    Solid,
    SeeThrough,
    /// Without a reason since that tick, but others may be near.
    Clearing(u64),
}

/// Of one car. Times are in ticks since the lights went out, and 0 is never.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shield {
    state: State,
    wrong_since: u64,
    slow_since: u64,
    /// Since when it isn't slow any more. Only after `NORMAL` does that count, so that nobody can creep on for good.
    quick_since: u64,
    put_back: u64,
    is_driven: bool,
    hits: u32,
    /// The time for driving into others ends here.
    until: u64,
    /// It is a danger that others don't see yet, and since when it isn't any more.
    is_danger: bool,
    normal_since: u64,
}

impl Shield {
    pub(super) fn add_to(&self, sum: &mut Sum) {
        let Shield {
            state, wrong_since, slow_since, quick_since, put_back, is_driven, hits, until, is_danger, normal_since
        } = self;
        let state = match state {
            State::Solid => 0,
            State::SeeThrough => 1,
            State::Clearing(since) => 2 + since,
        };
        let bits = *is_driven as u64 + 2 * *is_danger as u64;
        let words = [state, *wrong_since, *slow_since, *quick_since, *put_back, bits, *hits as u64, *until, *normal_since];
        words.iter().for_each(|word| sum.add(*word));
    }

    pub(super) fn new() -> Shield {
        Shield {
            state: State::Solid,
            wrong_since: 0,
            slow_since: 0,
            quick_since: 0,
            put_back: 0,
            is_driven: true,
            hits: 0,
            until: 0,
            is_danger: false,
            normal_since: 0,
        }
    }

    /// It stands in a free place now.
    pub(super) fn is_put_back(&mut self, time: u64) {
        (self.wrong_since, self.slow_since, self.is_danger, self.put_back) = (0, 0, false, time);
    }

    /// It drove into another car, in a clear case.
    pub(super) fn has_hit(&mut self, time: u64) {
        self.hits = self.hits.saturating_add(1);
        match self.hits {
            0 | 1 => {}
            2 => self.until = time + SECOND,
            _ => self.until = time + FURTHER,
        }
    }

    pub(super) fn is_wrong_way(&self, time: u64) -> bool {
        self.wrong_since > 0 && time >= self.wrong_since + TOLD
    }

    pub(super) fn is_see_through(&self) -> bool {
        !matches!(self.state, State::Solid)
    }

    pub(super) fn is_danger(&self) -> bool {
        self.is_danger && !self.is_see_through()
    }

    pub(super) fn reasons(&self, time: u64) -> Reasons {
        let lasts = |since: u64, long: u64| since > 0 && time >= since + long;
        Reasons {
            goes_wrong_way: lasts(self.wrong_since, WRONG_LONG),
            is_in_the_way: lasts(self.slow_since, SLOW_LONG),
            is_not_driven: !self.is_driven,
            drove_into_others: time < self.until,
        }
    }

    /// How it drives now. `usual` is below 0 if nobody knows.
    fn look(&mut self, now: &Seen, usual: f64, time: u64) {
        self.is_driven = now.is_driven;
        if now.along < WRONG {
            self.wrong_since = if self.wrong_since == 0 { time } else { self.wrong_since };
        } else if now.along > RIGHT || !self.reasons(time).goes_wrong_way {
            self.wrong_since = 0;
        }
        let least = if usual >= 0.0 { SLOW * usual } else { CREEPS };
        let is_slow = now.along < least;
        if is_slow {
            self.slow_since = if self.slow_since == 0 { time } else { self.slow_since };
            self.quick_since = 0;
        } else if self.quick_since == 0 {
            self.quick_since = time;
        } else if since(time, self.quick_since) >= NORMAL {
            self.slow_since = 0;
        }
        let begins = |then: u64| then > 0 && time >= then + TOLD;
        if self.wrong_since > 0 || is_slow {
            self.normal_since = 0;
            self.is_danger |= time >= EARLY && since(time, self.put_back) >= STARTS && (begins(self.wrong_since) || is_slow && begins(self.slow_since));
        } else if self.normal_since == 0 {
            self.normal_since = time;
        } else if since(time, self.normal_since) >= NORMAL {
            self.is_danger = false;
        }
    }
}

impl Stewards {
    /// Before the start all other reasons don't count yet. Nobody moves, so whoever is steered is solid at once, and needs no
    /// room, which the grid may not leave.
    pub(super) fn shield_the_unsteered(&mut self, count: usize) {
        for (shield, known) in self.shields.iter_mut().zip(&self.known).take(count) {
            shield.is_driven = known.last.is_driven || !known.last.is_there;
            shield.state = if shield.is_driven { State::Solid } else { State::SeeThrough };
        }
    }

    pub(super) fn shield(&mut self, count: usize) {
        let time = self.time;
        for car in 0..count.min(MOST_CARS) {
            let known = &self.known[car];
            let shield = &mut self.shields[car];
            if !known.last.is_there {
                // Nobody sees it. It comes back into a free place.
                (shield.wrong_since, shield.slow_since, shield.is_danger) = (0, 0, false);
                continue;
            }
            shield.look(&known.last, known.usual, time);
            let has_reason = shield.reasons(time).any();
            shield.state = match shield.state {
                _ if has_reason => State::SeeThrough,
                State::SeeThrough => State::Clearing(time),
                state => state,
            };
            if let State::Clearing(from) = self.shields[car].state {
                if self.has_room(car, time - from) {
                    self.shields[car].state = State::Solid;
                }
            }
        }
    }

    /// Whether the car can be touched again without hitting anybody at once.
    fn has_room(&self, car: usize, waited: u64) -> bool {
        let own = &self.known[car].last;
        (0..self.known.len()).all(|other| {
            let its = &self.known[other].last;
            if other == car || !its.is_there || self.shields[other].is_see_through() {
                return true;
            }
            let away = self.between(own.distance, its.distance);
            let closing = if away < 0.0 { its.along - own.along } else { own.along - its.along };
            let near = if waited < PATIENCE { closing.max(0.0) * TIME } else { 0.0 };
            away.abs() >= ROOM + near
        })
    }
}
