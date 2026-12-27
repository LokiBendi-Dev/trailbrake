//! What is usual along the track: how fast the cars were there last, and the least time that a piece of it took, or could.

use tb_types::DT;

use super::reference::{pieces, Reference};
use super::sum::Sum;
use super::{Seen, MOST_CARS};

/// A pass counts once the car hasn't left the road for so many ticks after it, nor before it.
const CLEAN: u64 = 3_000;
/// From the line at the start on, in m. Before that, all come from a standstill and drive around each other.
const FROM: f64 = 1_000.0;
/// Those that wait to be clean. In 3 s a car goes through 15 pieces at 100 m/s.
const WAITING: usize = 32;
/// More in a tick is a jump and no driving, in m.
const REACH: f64 = 1.0;

/// Between the starts of two pieces.
#[derive(Clone, Copy, Debug)]
struct Piece {
    /// Of each kind of car in s.
    least: [f64; MOST_CARS],
    /// A bit for each car that has driven it cleanly.
    whose: u32,
    /// Of each car at its start in m/s, when it was there last. Below 0, it never was.
    speeds: [f64; MOST_CARS],
}

#[derive(Clone, Copy, Debug)]
struct Pass {
    piece: usize,
    /// In s, and the speed at its end.
    took: f64,
    speed: f64,
    at: u64,
}

/// One car on its way.
#[derive(Clone, Copy, Debug)]
struct Way {
    /// The start of a piece that it last came to, counted from the start of the race, and when, in ticks. `None` after a
    /// jump.
    start: Option<(i64, f64)>,
    waiting: [Pass; WAITING],
    count: usize,
    was_off: u64,
}

#[derive(Clone, Debug)]
pub(super) struct Pace {
    /// Of a piece in m.
    size: f64,
    pieces: Vec<Piece>,
    ways: Vec<Way>,
    /// Without it, all cars count as one kind.
    reference: Option<Reference>,
}

impl Pace {
    pub(super) fn add_to(&self, sum: &mut Sum) {
        let Pace { size: _, pieces, ways, reference } = self;
        let kinds = reference.as_ref().map_or(1, |reference| reference.times.len());
        if let Some(Reference { times, kinds }) = reference {
            times.iter().flatten().for_each(|time| sum.float(*time));
            kinds.iter().for_each(|kind| sum.add(*kind as u64));
        }
        for Piece { least, whose, speeds } in pieces {
            least[..kinds].iter().for_each(|least| sum.float(*least));
            sum.add(*whose as u64);
            speeds[..ways.len()].iter().for_each(|speed| sum.float(*speed));
        }
        for Way { start, waiting, count, was_off } in ways {
            let (at, since) = start.unwrap_or((i64::MIN, 0.0));
            [at as u64, since.to_bits(), *count as u64, *was_off].iter().for_each(|word| sum.add(*word));
            for Pass { piece, took, speed, at } in &waiting[..*count] {
                [*piece as u64, took.to_bits(), speed.to_bits(), *at].iter().for_each(|word| sum.add(*word));
            }
        }
    }

    /// `reference` has to fit.
    pub(super) fn new(length: f64, cars: usize, reference: Option<&Reference>) -> Pace {
        let count = pieces(length);
        let pass = Pass { piece: 0, took: 0.0, speed: 0.0, at: 0 };
        let way = Way { start: None, waiting: [pass; WAITING], count: 0, was_off: 0 };
        let size = length / count as f64;
        Pace {
            size: if size > 0.1 { size } else { 0.1 },
            pieces: vec![Piece { least: [f64::INFINITY; MOST_CARS], whose: 0, speeds: [-1.0; MOST_CARS] }; count],
            ways: vec![way; cars],
            reference: reference.cloned(),
        }
    }

    fn kind(&self, car: usize) -> usize {
        self.reference.as_ref().map_or(0, |reference| reference.kinds[car])
    }

    /// The car was put back, or races no more.
    pub(super) fn forget(&mut self, car: usize) {
        self.ways[car].start = None;
        self.ways[car].count = 0;
    }

    /// The car drove from `last` to `now` in this tick.
    pub(super) fn pass(&mut self, car: usize, last: &Seen, now: &Seen, time: u64, is_clean: bool) {
        let (size, kind) = (self.size, self.kind(car));
        let way = &mut self.ways[car];
        if !is_clean {
            way.was_off = time;
            way.count = 0;
        }
        // The oldest one, if it is clean by now. No car passes two pieces in a tick.
        if way.count > 0 && way.waiting[0].at + CLEAN <= time {
            let Pass { piece, took, speed, .. } = way.waiting[0];
            way.waiting.copy_within(1.., 0);
            way.count -= 1;
            let next = (piece + 1) % self.pieces.len();
            self.pieces[next].speeds[car] = speed;
            let piece = &mut self.pieces[piece];
            piece.least[kind] = piece.least[kind].min(took);
            piece.whose |= 1 << car;
        }
        let moved = now.metres - last.metres;
        if !(moved.abs() < REACH) {
            way.start = None;
            return;
        }
        let (from, to) = ((last.metres / size).floor(), (now.metres / size).floor());
        if to <= from {
            // Backwards over a start, the time since then says nothing.
            if to < from {
                way.start = None;
            }
            return;
        }
        let at = time as f64 - 1.0 + (to * size - last.metres) / moved;
        let to = to as i64;
        let start = way.start;
        way.start = Some((to, at));
        let Some((before, since)) = start else { return };
        let was_off_lately = way.was_off > 0 && way.was_off + CLEAN > time;
        if before != to - 1 || before as f64 * size < FROM || was_off_lately || way.count >= WAITING {
            return;
        }
        let piece = before.rem_euclid(self.pieces.len() as i64) as usize;
        way.waiting[way.count] = Pass { piece, took: (at - since) * DT, speed: now.along, at: time };
        way.count += 1;
    }

    /// What others drive at this distance in m/s: the middle one of at least two.
    pub(super) fn others(&self, car: usize, distance: f64) -> Option<f64> {
        self.between(distance, |piece| self.middle(car, piece))
    }

    /// What the car itself drove there last.
    pub(super) fn own(&self, car: usize, distance: f64) -> Option<f64> {
        self.between(distance, |piece| self.speed(car, piece))
    }

    fn speed(&self, car: usize, piece: usize) -> Option<f64> {
        self.pieces[piece].speeds.get(car).copied().filter(|speed| *speed >= 0.0)
    }

    fn between(&self, distance: f64, speed: impl Fn(usize) -> Option<f64>) -> Option<f64> {
        let place = distance / self.size;
        let piece = (place as usize).min(self.pieces.len() - 1);
        let (a, b) = (speed(piece)?, speed((piece + 1) % self.pieces.len())?);
        Some(math::blend(a, b, math::clamp_finite(place - piece as f64, 0.0, 1.0)))
    }

    fn middle(&self, car: usize, piece: usize) -> Option<f64> {
        let speeds = &self.pieces[piece].speeds;
        let mut sorted = [0.0; MOST_CARS];
        let mut count = 0;
        for (other, &speed) in speeds.iter().enumerate() {
            if other != car && speed >= 0.0 {
                let mut at = count;
                while at > 0 && sorted[at - 1] > speed {
                    sorted[at] = sorted[at - 1];
                    at -= 1;
                }
                sorted[at] = speed;
                count += 1;
            }
        }
        if count >= 2 { Some(sorted[count / 2]) } else { None }
    }

    /// The least clean time of this kind of car from one place to another in s, both in m since the start of the race.
    /// `None` if the car itself hasn't driven all of it cleanly.
    pub(super) fn least(&self, car: usize, from: f64, to: f64) -> Option<f64> {
        let kind = self.kind(car);
        let least = |piece: usize| {
            let Piece { least, whose, .. } = &self.pieces[piece];
            if whose & (1 << car) == 0 { None } else { Some(least[kind]) }
        };
        if from >= 0.0 { self.sum(from, to, least) } else { None }
    }

    /// What this kind of car needs for it at its best. The grid is before the line, so at the end of a lap.
    pub(super) fn best(&self, car: usize, from: f64, to: f64) -> Option<f64> {
        let times = &self.reference.as_ref()?.times[self.kind(car)];
        self.sum(from, to, |piece| Some(times[piece]))
    }

    /// `None` as well for more than a lap.
    fn sum(&self, from: f64, to: f64, time: impl Fn(usize) -> Option<f64>) -> Option<f64> {
        let count = self.pieces.len() as i64;
        if !(to > from && to - from <= count as f64 * self.size) {
            return None;
        }
        let first = (from / self.size).floor() as i64;
        let mut sum = 0.0;
        for piece in (0..=count).map(|i| first.saturating_add(i)) {
            let start = piece as f64 * self.size;
            if start >= to {
                break;
            }
            sum += time(piece.rem_euclid(count) as usize)? * (to.min(start + self.size) - from.max(start)) / self.size;
        }
        Some(sum)
    }
}
