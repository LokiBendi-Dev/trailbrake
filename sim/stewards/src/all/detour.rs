//! Time gained off the road.

use tb_types::DT;

use super::pace::Pace;
use super::Seen;

/// The stretch goes on for so many m after the car is back on the road, and for so many ticks at least.
const AFTER: f64 = 100.0;
const STAYS: u64 = 1_000;
/// In s. The computer's drivers were quicker than the least times by up to 0.17 s without leaving the road.
const LEAST: f64 = 0.3;
/// Nobody drives faster in m/s, so whoever did has jumped across the infield.
const JUMP: f64 = 100.0;

/// A stretch that began by leaving the road.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    /// When and where the car was last on the road, in ticks and m.
    began: u64,
    from: f64,
    /// When and where it came back.
    back: Option<(u64, f64)>,
    is_excused: bool,
}

/// Of one car. Without a stretch, it is on the road.
#[derive(Clone, Copy, Debug)]
pub(super) struct Detour {
    stretch: Option<Stretch>,
}

impl Detour {
    pub(super) const NONE: Detour = Detour { stretch: None };

    /// One tick on. It tells what was gained in s, once the stretch is over. A car that leaves the road again before that
    /// is still in the same stretch.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn go_on(&mut self, last: &Seen, now: &Seen, time: u64, is_excused: bool, car: usize, pace: &Pace) -> Option<f64> {
        if now.is_off {
            let fresh = Stretch { began: time - 1, from: last.metres, back: None, is_excused: false };
            let stretch = self.stretch.get_or_insert(fresh);
            stretch.back = None;
            stretch.is_excused |= is_excused;
            return None;
        }
        let stretch = self.stretch.as_mut()?;
        let (since, at) = *stretch.back.get_or_insert((time, now.metres));
        if time - since < STAYS || now.metres < at + AFTER {
            return None;
        }
        let stretch = *stretch;
        self.stretch = None;
        stretch.gain(now.metres, time, car, pace)
    }

    /// The car was put back, is out or `is_home`, and was last at `last`. What it gained is taken away from it only if it
    /// is put back while still off the road, since it stands again where it was last on it.
    pub(super) fn end(&mut self, last: &Seen, time: u64, is_home: bool, car: usize, pace: &Pace) -> Option<f64> {
        let stretch = self.stretch.take()?;
        if stretch.back.is_some() || is_home { stretch.gain(last.metres, time, car, pace) } else { None }
    }
}

impl Stretch {
    fn gain(&self, to: f64, time: u64, car: usize, pace: &Pace) -> Option<f64> {
        if self.is_excused {
            return None;
        }
        let took = time.saturating_sub(self.began) as f64 * DT;
        let jumped = (to - self.from) / JUMP - took;
        let gained = pace.least(car, self.from, to).map_or(0.0, |least| least - took);
        if gained > LEAST || jumped > 0.0 { Some(gained.max(jumped)) } else { None }
    }
}
