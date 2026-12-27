//! Time gained off the road.

use tb_types::DT;

use super::sum::Sum;
use super::pace::Pace;
use super::Seen;

/// The stretch goes on for so many m after the car is back on the road.
const AFTER: f64 = 100.0;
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
    /// Where it came back.
    back: Option<f64>,
    /// It was hit or warned just before it left the road.
    is_excused: bool,
}

/// Of one car. Without a stretch, it is on the road.
#[derive(Clone, Copy, Debug)]
pub(super) struct Detour {
    stretch: Option<Stretch>,
    /// What the last stretch gained in s that could be compared, or lost if it is below 0.
    pub(super) compared: Option<f64>,
}

impl Detour {
    pub(super) fn add_to(&self, sum: &mut Sum) {
        let Detour { stretch, compared } = self;
        sum.add(compared.map_or(0, |gained| gained.to_bits()));
        let Some(Stretch { began, from, back, is_excused }) = stretch else { return sum.add(0) };
        let words = [1 + *began, from.to_bits(), back.map_or(0, |at| at.to_bits()), back.is_some() as u64, *is_excused as u64];
        words.iter().for_each(|word| sum.add(*word));
    }

    pub(super) const NONE: Detour = Detour { stretch: None, compared: None };

    /// One tick on. It tells what was gained in s, once the stretch is over. A car that leaves the road again before that
    /// is still in the same stretch.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn go_on(&mut self, last: &Seen, now: &Seen, time: u64, is_excused: bool, car: usize, pace: &Pace) -> Option<f64> {
        if now.is_off {
            let fresh = Stretch { began: time - 1, from: last.metres, back: Some(last.metres), is_excused: false };
            let stretch = self.stretch.get_or_insert(fresh);
            // Only now, if it has just left it. What happens later on doesn't make it quicker.
            stretch.is_excused |= is_excused && stretch.back.is_some();
            stretch.back = None;
            return None;
        }
        let stretch = self.stretch.as_mut()?;
        let at = *stretch.back.get_or_insert(now.metres);
        if now.metres < at + AFTER {
            return None;
        }
        let stretch = *stretch;
        self.stretch = None;
        self.judge(stretch, now.metres, time, car, pace)
    }

    /// The car was put back, is out or `is_home`, and was last at `last`. What it gained is taken away from it only if it
    /// is put back while still off the road, since it stands again where it was last on it.
    pub(super) fn end(&mut self, last: &Seen, time: u64, is_home: bool, car: usize, pace: &Pace) -> Option<f64> {
        let stretch = self.stretch.take()?;
        if stretch.back.is_some() || is_home { self.judge(stretch, last.metres, time, car, pace) } else { None }
    }

    fn judge(&mut self, stretch: Stretch, to: f64, time: u64, car: usize, pace: &Pace) -> Option<f64> {
        let took = time.saturating_sub(stretch.began) as f64 * DT;
        let jumped = (to - stretch.from) / JUMP - took;
        let least = if stretch.is_excused { None } else { pace.least(car, stretch.from, to) };
        self.compared = least.map(|least| least - took).or(self.compared);
        let gained = least.map_or(0.0, |least| least - took);
        if gained > LEAST || jumped > 0.0 { Some(gained.max(jumped)) } else { None }
    }
}
