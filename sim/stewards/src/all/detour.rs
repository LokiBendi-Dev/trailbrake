//! Time gained off the road.

use tb_types::DT;

use super::sum::Sum;
use super::pace::Pace;
use super::Seen;

/// The stretch goes on for so many m after the car is back on the road.
const AFTER: f64 = 100.0;
/// In s. Clean drivers were quicker by up to 0.41 s, a person in a later lap.
const FREE: f64 = 0.5;
/// But at least this share of the stretch's time, where the car has a clean lap, and where it has none.
const LEAST_SHARE: f64 = 0.02;
const BEST_SHARE: f64 = 0.05;
/// Nobody drives faster in m/s, so whoever did has jumped across the infield.
const JUMP: f64 = 100.0;

/// As many ticks off the road in a row are worth telling the driver.
const LONG: u64 = 300;

/// Whose time it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Against {
    /// The least clean times of its kind of car in this race.
    CleanTimes,
    /// The reference lap.
    Reference,
}

/// What a stretch off the road is compared with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measure {
    pub against: Against,
    /// What it would have taken on the road in s.
    pub time: f64,
    /// A gain up to this many s has no ruling.
    pub free: f64,
}

impl Measure {
    /// From one place to another, in m since the start of the race.
    pub(super) fn of(pace: &Pace, car: usize, from: f64, to: f64) -> Option<Measure> {
        let best = pace.best(car, from, to);
        if let Some(least) = pace.least(car, from, to) {
            // Slow opponents, or a queue, make the least times too long for somebody quick.
            let (time, against) = match best {
                Some(best) if best < least => (best, Against::Reference),
                _ => (least, Against::CleanTimes),
            };
            return Some(Measure { against, time, free: FREE.max(LEAST_SHARE * time) });
        }
        let time = best?;
        Some(Measure { against: Against::Reference, time, free: FREE.max(BEST_SHARE * time) })
    }
}

/// How a stretch off the road was judged, for whoever wants to check it afterwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Account {
    /// The tick in which it was, since the lights went out.
    pub at: u64,
    /// In m since the start of the race.
    pub from: f64,
    pub to: f64,
    /// In s.
    pub took: f64,
    /// `None` if there was nothing to compare it with, or an excuse.
    pub measure: Option<Measure>,
    /// The car was hit just before it left the road, or was shown a yellow flag.
    pub is_excused: bool,
    /// It was off for so long in a row that its driver was told.
    pub is_long: bool,
    /// What the ruling says in s, if there was one.
    pub ruled: Option<f64>,
}

/// How a car is off the road, for its driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outing {
    /// There is nothing to tell: it is on the road, was off it for less than 0.3 s at a time, or nothing was judged.
    None,
    Off,
    /// It has been on the road again since this tick, and what it gained isn't certain yet.
    Back { since: u64 },
    /// In this tick it was compared with others, and gained too little for a ruling.
    Cleared { at: u64 },
}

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
    /// The last tick on the road, or once it is back, the first one there.
    turned: u64,
    /// It was off for `LONG` in a row.
    is_long: bool,
}

/// Of one car. Without a stretch, it is on the road.
#[derive(Clone, Copy, Debug)]
pub(super) struct Detour {
    stretch: Option<Stretch>,
    /// What the last stretch gained in s that could be compared, or lost if it is below 0.
    pub(super) compared: Option<f64>,
    /// The tick in which the last long stretch ended without a ruling, or 0 if it ended in another way.
    cleared: u64,
    /// Of the last stretch that was judged. Nothing goes by it.
    pub(super) account: Option<Account>,
}

impl Detour {
    pub(super) fn add_to(&self, sum: &mut Sum) {
        let Detour { stretch, compared, cleared, account: _ } = self;
        sum.add(*cleared);
        sum.add(compared.map_or(0, |gained| gained.to_bits()));
        let Some(Stretch { began, from, back, is_excused, turned, is_long }) = stretch else { return sum.add(0) };
        let words = [1 + *began, from.to_bits(), back.map_or(0, |at| at.to_bits()), back.is_some() as u64, *is_excused as u64];
        words.iter().for_each(|word| sum.add(*word));
        sum.add(*turned * 2 + *is_long as u64);
    }

    pub(super) const NONE: Detour = Detour { stretch: None, compared: None, cleared: 0, account: None };

    pub(super) fn outing(&self) -> Outing {
        match self.stretch {
            Some(Stretch { is_long: true, back: None, .. }) => Outing::Off,
            Some(Stretch { is_long: true, turned, .. }) => Outing::Back { since: turned },
            _ if self.cleared > 0 => Outing::Cleared { at: self.cleared },
            _ => Outing::None,
        }
    }

    /// One tick on. It tells what was gained in s, once the stretch is over. A car that leaves the road again before that
    /// is still in the same stretch.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn go_on(&mut self, last: &Seen, now: &Seen, time: u64, is_excused: bool, car: usize, pace: &Pace) -> Option<f64> {
        if now.is_off {
            let (began, from) = (time - 1, last.metres);
            let fresh = Stretch { began, from, back: Some(from), is_excused: false, turned: began, is_long: false };
            let stretch = self.stretch.get_or_insert(fresh);
            // Only now, if it has just left it. What happens later on doesn't make it quicker.
            stretch.is_excused |= is_excused && stretch.back.is_some();
            if stretch.back.take().is_some() {
                stretch.turned = time - 1;
            }
            stretch.is_long |= time - stretch.turned >= LONG;
            return None;
        }
        let stretch = self.stretch.as_mut()?;
        if stretch.back.is_none() {
            stretch.turned = time;
        }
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
        // Nobody has to hear then that it was nothing.
        self.cleared = 0;
        let stretch = self.stretch.take()?;
        if stretch.back.is_none() && !is_home {
            return None;
        }
        let gained = self.judge(stretch, last.metres, time, car, pace);
        self.cleared = 0;
        gained
    }

    fn judge(&mut self, stretch: Stretch, to: f64, time: u64, car: usize, pace: &Pace) -> Option<f64> {
        let took = time.saturating_sub(stretch.began) as f64 * DT;
        let jumped = (to - stretch.from) / JUMP - took;
        let measure = if stretch.is_excused { None } else { Measure::of(pace, car, stretch.from, to) };
        self.compared = measure.map(|measure| measure.time - took).or(self.compared);
        let (gained, free) = measure.map_or((0.0, FREE), |measure| (measure.time - took, measure.free));
        let is_gain = gained > free || jumped > 0.0;
        let Stretch { from, is_long, is_excused, .. } = stretch;
        let ruled = is_gain.then(|| gained.max(jumped));
        self.account = Some(Account { at: time, from, to, took, measure, is_excused, is_long, ruled });
        if is_long {
            self.cleared = if measure.is_some() && !is_gain { time } else { 0 };
        }
        ruled
    }
}
