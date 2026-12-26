//! How far apart cars are in time: how long ago the one ahead was where the one behind is now.

use math::clamp;
use tb_types::DT;

/// The cars' times are kept for each of these pieces of the race, in m.
const PIECE: f64 = 20.0;
/// No race is longer, in m. A server may say anything.
const LONGEST: f64 = 1e6;
/// Cars with higher numbers have no gaps.
const MOST: usize = 64;

/// When one car was where.
#[derive(Clone, Default)]
struct Trail {
    /// At each multiple of `PIECE` since the line at the start, in ticks since the lights went out. Not a number where
    /// the car already was past it at the first look.
    times: Vec<f64>,
    /// The metres and the time at the last look.
    last: Option<(f64, f64)>,
}

impl Trail {
    fn go_on(&mut self, metres: f64, time: f64) {
        let metres = metres.min(LONGEST);
        // Where it was before the first look, nobody knows.
        let (from, since) = self.last.unwrap_or((metres, f64::NAN));
        while self.times.len() as f64 * PIECE <= metres {
            let mark = self.times.len() as f64 * PIECE;
            let share = clamp(math::divide_or(mark - from, metres - from, 1.0), 0.0, 1.0);
            self.times.push(if mark == metres { time } else { since + share * (time - since) });
        }
        self.last = Some((metres, time));
    }

    /// `None` where it hasn't been.
    fn time_at(&self, metres: f64) -> Option<f64> {
        let (last, now) = self.last?;
        if !(metres >= 0.0 && metres <= last) {
            return None;
        }
        let piece = (metres / PIECE) as usize;
        let start = self.times.get(piece).copied().filter(|start| start.is_finite())?;
        let mark = piece as f64 * PIECE;
        let (end, there) = match self.times.get(piece + 1) {
            Some(end) => (*end, mark + PIECE),
            None => (now, last),
        };
        Some(start + clamp(math::divide_or(metres - mark, there - mark, 0.0), 0.0, 1.0) * (end - start))
    }
}

/// It follows one race after another.
#[derive(Clone, Default)]
pub struct Gaps {
    trails: Vec<Trail>,
    /// Of the race at the last look.
    time: u64,
}

impl Gaps {
    pub fn new() -> Gaps {
        Gaps::default()
    }

    /// Once a frame: the race's time in ticks since the lights went out, and how far each car has come by its number, in m.
    pub fn look(&mut self, time: u64, cars: impl IntoIterator<Item = (usize, f64)>) {
        if time < self.time || time == 0 {
            self.trails.clear();
        }
        self.time = time;
        if time == 0 {
            return;
        }
        for (number, metres) in cars {
            if number < MOST {
                if self.trails.len() <= number {
                    self.trails.resize(number + 1, Trail::default());
                }
                self.trails[number].go_on(metres, time as f64);
            }
        }
    }

    /// How long ago this car was where it had come so far, in s. `None` if nobody knows.
    pub fn since(&self, number: usize, metres: f64) -> Option<f64> {
        let then = self.trails.get(number)?.time_at(metres)?;
        Some((self.time as f64 - then).max(0.0) * DT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_car_that_is_nowhere_takes_no_room() {
        let mut trail = Trail::default();
        for metres in [-1e300, 1e300, f64::INFINITY, f64::NAN, -5.0] {
            trail.go_on(metres, 1.0);
            assert!(trail.times.len() <= (LONGEST / PIECE) as usize + 1);
        }
        let mut gaps = Gaps::new();
        gaps.look(1, [(usize::MAX, 5.0)]);
        assert!(gaps.trails.is_empty() && gaps.since(usize::MAX, 0.0).is_none());
    }

    /// 50 m/s, looked at 60 times a second, which hits no mark exactly.
    #[test]
    fn a_trail_knows_when_the_car_was_where() {
        let mut trail = Trail::default();
        for frame in 0..=600 {
            let time = frame as f64 * 1000.0 / 60.0;
            trail.go_on(-8.0 + 0.05 * time, time);
        }
        for metres in [0.0, 1.0, 20.0, 333.3, 491.9] {
            let time = trail.time_at(metres).unwrap();
            assert!((time - (metres + 8.0) / 0.05).abs() < 1e-6, "{metres} m at {time}");
        }
        assert!(trail.time_at(-1.0).is_none() && trail.time_at(492.1).is_none() && trail.time_at(f64::NAN).is_none());
    }

    /// Stopped, or set back a little by a missed sector, it keeps the times from before.
    #[test]
    fn a_trail_that_goes_back_keeps_its_times() {
        let mut trail = Trail::default();
        trail.go_on(0.0, 0.0);
        trail.go_on(100.0, 2000.0);
        trail.go_on(70.0, 5000.0);
        assert!(trail.time_at(50.0) == Some(1000.0) && trail.time_at(90.0).is_none());
        trail.go_on(100.0, 6000.0);
        trail.go_on(120.0, 7000.0);
        assert!(trail.time_at(110.0) == Some(4500.0) && trail.time_at(120.0) == Some(7000.0));
    }

    /// Two at 50 m/s, 100 m apart, and then another race.
    #[test]
    fn it_is_the_time_between_two_cars() {
        let mut gaps = Gaps::new();
        for time in (16..20_000).step_by(17) {
            let metres = 0.05 * time as f64;
            gaps.look(time, [(3, metres + 100.0), (0, metres)]);
            let gap = gaps.since(3, metres);
            assert!(time < 2500 || gap.is_some_and(|gap| (gap - 2.0).abs() < 0.02), "{time}: {gap:?}");
        }
        assert!(gaps.since(0, 5000.0).is_none(), "it hasn't been there");
        gaps.look(20, [(3, 101.0), (0, 1.0)]);
        assert!(gaps.since(3, 1.0).is_none());
    }
}
