//! Where cars will be in the next seconds.

use math::{blend, clamp};
use race::Digest;
use tb_types::DT;

use super::circuit::Circuit;
use super::sights::Sight;
use super::Form;

/// How far a driver looks ahead, in steps of `STEP` s.
pub(super) const STEPS: usize = 30;
pub(super) const STEP: f64 = 0.2;
/// Whoever moves across the track goes on for so long, ever more slowly, in s.
const DRIFTS: f64 = 1.0;
/// Whoever brakes goes on with that for so long, in s.
const BRAKES: f64 = 1.0;
/// Whoever goes towards the line at a crawl, or by more than so many m across for each m along the road, comes back from
/// beside the road. They go on with that for so long, in s, but not beyond the line.
const STEEP: f64 = 0.3;
const CROSSES: f64 = 3.0;
/// Whoever slows down by at least so much, in m/s^2, before a bend goes on with that until they are as slow as the bend asks.
const FOR_A_BEND: f64 = 3.0;
/// A car that slides across the road gets at least so much slower, in m/s^2.
const SLIDES: f64 = 5.0;
/// The time in which it comes back to the line, in s, and a speed in m/s below which it doesn't.
const COMES_BACK: f64 = 8.0;
const CRAWLS: f64 = 5.0;

/// What a car is up to: for each step the way along the track from where it was, and the offset, both in m.
///
/// An opponent tells the others what it has decided, as one sees from a car's nose and speed what its driver wants. For
/// everybody else it is a guess.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Future {
    /// When it began.
    pub(super) tick: u64,
    pub(super) way: [f64; STEPS + 1],
    pub(super) offset: [f64; STEPS + 1],
    /// Whether it is on the way from one place across the track to another.
    pub(super) is_moving: bool,
    /// Nobody has told it.
    pub(super) is_guess: bool,
    /// So many m more than usual it takes to each side, since it slides across the road.
    pub(super) wide: f64,
}

impl Future {
    pub(super) fn standing(tick: u64, offset: f64) -> Future {
        Future { tick, way: [0.0; STEPS + 1], offset: [offset; STEPS + 1], is_moving: false, is_guess: false, wide: 0.0 }
    }

    /// Of a car whose driver nobody knows. It takes the bends as the line does, bit by bit comes nearer to it, and gets
    /// no quicker than the road allows. If it brakes or moves across the track, it goes on with that for a moment.
    /// `caps` are the greatest speeds of the best driver on the line. Without them, every braking zone would come as a
    /// surprise.
    pub(super) fn guess(tick: u64, circuit: &Circuit, caps: &[f64], sight: &Sight) -> Future {
        let wide = if sight.slides { 0.5 * (circuit.form.length - circuit.form.width) } else { 0.0 };
        let mut future = Future { is_guess: true, wide, ..Future::standing(tick, sight.offset) };
        // Whoever slides does so until they stand.
        let (slows, brakes) = if sight.slides { (sight.slows.max(SLIDES), f64::MAX) } else { (sight.slows, BRAKES) };
        // Others brake earlier than the best driver, whose `caps` are still high there.
        let stop = if slows > FOR_A_BEND { 0.5 * sight.speed * sight.speed / slows } else { 0.0 };
        let stops = (stop / circuit.spacing()) as usize;
        let near = circuit.station(sight.distance);
        let bend = (0..stops).fold(f64::MAX, |least, k| least.min(caps[(near + k) % caps.len()]));
        let (mut way, mut speed) = (0.0, sight.speed);
        let line = |way: f64| circuit.targets[0][circuit.station(sight.distance + way)];
        let beside = sight.offset - line(0.0);
        // One that stands, crawls or slides doesn't follow the line.
        let is_moving = sight.speed > CRAWLS && !sight.slides;
        let aside = if is_moving { sight.aside - (line(0.5 * speed) - line(0.0)) * 2.0 } else { sight.aside };
        let is_steep = sight.speed.abs() <= CRAWLS || sight.aside.abs() > STEEP * sight.speed.abs();
        let crosses = is_steep && !sight.slides && sight.aside * beside < 0.0;
        for step in 1..STEPS + 1 {
            if ((step - 1) as f64 * STEP < brakes || speed > bend) && speed > 0.0 {
                speed = (speed - slows * STEP).max(0.0);
            }
            speed = speed.min(caps[circuit.station(sight.distance + way)].max(0.0));
            way += speed * STEP;
            future.way[step] = way;
            let time = step as f64 * STEP;
            let drifted = time.min(DRIFTS) * (1.0 - 0.5 * time.min(DRIFTS) / DRIFTS);
            let (right, left) = circuit.room(circuit.station(sight.distance + way));
            let (right, left) = (right.min(sight.offset), left.max(sight.offset));
            future.offset[step] = if crosses {
                let there = sight.offset + sight.aside * time.min(CROSSES);
                clamp(there, sight.offset.min(line(way)), sight.offset.max(line(way)))
            } else {
                let turned = if is_moving { line(way) + beside * (1.0 - time / COMES_BACK) } else { sight.offset };
                clamp(turned + aside * drifted, right, left)
            };
        }
        future
    }

    /// The way, the offset and the speed `time` s after the beginning.
    pub(super) fn at(&self, time: f64) -> (f64, f64, f64) {
        let at = clamp(time / STEP, 0.0, STEPS as f64);
        let low = (at as usize).min(STEPS - 1);
        let share = at - low as f64;
        let speed = (self.way[low + 1] - self.way[low]) / STEP;
        // Beyond the end it goes on like that.
        let more = (time - STEPS as f64 * STEP).max(0.0) * speed;
        (
            blend(self.way[low], self.way[low + 1], share) + more,
            blend(self.offset[low], self.offset[low + 1], share),
            speed,
        )
    }

    pub(super) fn add_to(&self, digest: &mut Digest) {
        digest.add(4 * self.tick + 2 * self.is_guess as u64 + self.is_moving as u64);
        self.way.iter().chain(&self.offset).chain([&self.wide]).for_each(|number| digest.add_float(*number));
    }
}

/// Somebody brakes hard who gets slower by more than this in m/s^2 over the next `BRAKES_SOON` s.
const BRAKES_HARD: f64 = 3.0;
const BRAKES_SOON: f64 = 0.6;
/// Where they may be by then, in so many s.
const MOVES_OVER: [f64; 4] = [0.0, 0.3, 0.6, 0.9];
/// So much more room in m than others has to be beside them, before somebody goes there.
const BESIDE: f64 = 1.8;
/// A slow car that is off its way comes back to it within so many m.
const BACK_ON_WAY: f64 = 12.0;

/// Another car, as a driver takes it to be.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rival<'a> {
    /// Its middle is so far ahead along the track in m, or behind if it is below 0.
    pub(super) gap: f64,
    /// Across the track in m, and along it in m/s.
    pub(super) offset: f64,
    pub(super) speed: f64,
    pub(super) future: &'a Future,
    /// Of `future`, in s.
    pub(super) age: f64,
    /// It is about a lap further, and the rules are on: it is let past, and stays past.
    pub(super) laps: bool,
    /// It has no speed, although the lights have long been out, and this car is slow. So there is time to go round it.
    pub(super) stands: bool,
    /// If it stands, by how much more than half its width it reaches to each side in m, since it may stand across the road.
    pub(super) reaches: f64,
}

impl Rival<'_> {
    /// Whether a way with these offsets leads past this car, which stands, with so much `room` in m between the sides. The
    /// driver is `error` m to the left of that way now.
    pub(super) fn is_passed(&self, circuit: &Circuit, offsets: &[f64], distance: f64, error: f64, room: f64) -> bool {
        let Form { length, width, .. } = circuit.form;
        let (from, to) = ((self.gap - length - 0.5).max(0.0), self.gap + length);
        let steps = ((to - from).max(0.0) / circuit.spacing()) as usize + 1;
        (0..steps + 1).all(|k| {
            let way = from + k as f64 * circuit.spacing();
            let left = error * (1.0 - way / BACK_ON_WAY).max(0.0);
            (offsets[circuit.station(distance + way)] + left - self.offset).abs() > width + self.reaches + room
        })
    }

    pub(super) fn of<'a>(sight: &Sight, gap: f64, future: &'a Future, tick: u64) -> Rival<'a> {
        let age = tick.saturating_sub(future.tick) as f64 * DT;
        Rival { gap, offset: sight.offset, speed: sight.speed, future, age, laps: false, stands: false, reaches: 0.0 }
    }

    /// Its gap from where the driver is now, its offset and its speed in `time` s: by what it is up to, and in the
    /// beginning also by where it really is.
    pub(super) fn after(&self, time: f64) -> (f64, f64, f64) {
        let (then, then_offset, speed) = self.future.at(self.age + time);
        let (now, now_offset, _) = self.future.at(self.age);
        let fading = clamp(1.0 - time, 0.0, 1.0);
        (self.gap + then - now, then_offset + fading * (self.offset - now_offset), speed)
    }

    /// Whether it is a stranger who brakes hard in `time` s, and may then stay in front of a car at this offset, or come
    /// there. Nobody goes beside them until there is room.
    pub(super) fn shuts(&self, time: f64, offset: f64, width: f64) -> bool {
        let (_, there, then) = self.after(time);
        let then = if time > 0.0 { then } else { self.speed };
        let brakes_hard = then - self.after(time + BRAKES_SOON).2 > BRAKES_HARD * BRAKES_SOON;
        let apart = |soon: f64| (there + self.drift(time + soon) - self.drift(time) - offset).abs();
        let is_near = |&soon: &f64| apart(soon) - BESIDE < width + 0.2 + self.future.wide;
        self.future.is_guess && brakes_hard && MOVES_OVER.iter().any(is_near)
    }

    /// How far it moves to the left in the next `time` s.
    pub(super) fn drift(&self, time: f64) -> f64 {
        self.future.at(self.age + time).1 - self.future.at(self.age).1
    }
}
