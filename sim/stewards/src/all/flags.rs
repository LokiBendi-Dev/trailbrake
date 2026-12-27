//! Which flag each car is shown. A flag only informs.

use super::sum::Sum;
use super::{Stewards, MOST_CARS};

/// Whoever laps a car is at least so many laps further, and so many s behind it on the road for the flag to come out. It
/// goes in once that is more than the last number.
const LAPS: f64 = 0.5;
const NEAR: f64 = 1.5;
const GONE: f64 = 2.5;
/// Yellow is shown so many m before the place.
const BEFORE: f64 = 300.0;
/// Slower than this in m/s, nobody comes to lap anybody.
const COMES: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flag {
    None,
    /// Somebody comes to lap it.
    Blue,
    /// A car is in the way or goes the wrong way, so many m ahead.
    Yellow { ahead: f64 },
}

#[derive(Clone, Debug)]
pub(super) struct Flags {
    shown: [Flag; MOST_CARS],
    /// Who comes to lap each car.
    laps: [Option<usize>; MOST_CARS],
}

impl Flags {
    pub(super) fn add_to(&self, sum: &mut Sum) {
        let Flags { shown, laps } = self;
        for flag in shown {
            match flag {
                Flag::None => sum.add(0),
                Flag::Blue => sum.add(1),
                Flag::Yellow { ahead } => {
                    sum.add(2);
                    sum.float(*ahead);
                }
            }
        }
        laps.iter().for_each(|leader| sum.add(leader.map_or(0, |leader| 1 + leader as u64)));
    }

    pub(super) fn new() -> Flags {
        Flags { shown: [Flag::None; MOST_CARS], laps: [None; MOST_CARS] }
    }

    pub(super) fn of(&self, car: usize) -> Flag {
        self.shown.get(car).copied().unwrap_or(Flag::None)
    }
}

impl Stewards {
    pub(super) fn show_flags(&mut self, count: usize) {
        for car in 0..count.min(MOST_CARS) {
            let own = &self.known[car].last;
            let (is_there, is_racing) = (own.is_there, own.is_there && own.is_racing);
            let leader = match self.flags.laps[car] {
                Some(leader) if is_racing && self.laps(leader, car, GONE) => Some(leader),
                _ if is_racing => (0..count).find(|&leader| self.laps(leader, car, NEAR)),
                _ => None,
            };
            self.flags.laps[car] = leader;
            let danger = if is_there { self.danger_ahead(car, count) } else { None };
            if danger.is_some() {
                self.known[car].saw_yellow = self.time;
            }
            self.flags.shown[car] = match (danger, leader) {
                (Some(ahead), _) => Flag::Yellow { ahead },
                (None, Some(_)) => Flag::Blue,
                (None, None) => Flag::None,
            };
        }
    }

    /// Whether `leader` is about to lap `car`, less than so many s behind it.
    fn laps(&self, leader: usize, car: usize, near: f64) -> bool {
        let (its, own) = (&self.known[leader].last, &self.known[car].last);
        if leader == car || !its.is_there || !its.is_racing || self.shields[leader].is_see_through() {
            return false;
        }
        let behind = (own.distance - its.distance).rem_euclid(self.length);
        its.metres - own.metres >= LAPS * self.length && its.along > COMES && behind < near * its.along
    }

    /// How far ahead the next danger is in m.
    fn danger_ahead(&self, car: usize, count: usize) -> Option<f64> {
        let mut nearest = None;
        for other in 0..count.min(MOST_CARS) {
            let its = &self.known[other].last;
            if other == car || !its.is_there || !self.shields[other].is_danger() {
                continue;
            }
            let ahead = (its.distance - self.known[car].last.distance).rem_euclid(self.length);
            if ahead < BEFORE && nearest.is_none_or(|least| ahead < least) {
                nearest = Some(ahead);
            }
        }
        nearest
    }
}
