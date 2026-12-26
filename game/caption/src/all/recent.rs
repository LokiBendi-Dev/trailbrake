//! What was just told, and for how long it still stands there.

use super::fight::Trend;
use super::story::{Gap, Part, State, Story};

/// How long a name stands after a cut, and a new best lap, in s.
const NAME: f64 = 6.0;
const BEST: f64 = 6.0;
/// A gap in the order holds still for so long, in s, or nobody could read it.
const HOLD: f64 = 0.5;
/// Who comes back to the track is still called off for so long, in s.
const OFF: f64 = 1.5;
/// Two in a fight are no further apart than this when it begins, and than the second later, in s.
const CLOSE: f64 = 1.5;
const APART: f64 = 2.5;
/// How fast the two means of a gap follow it, in 1/s, and by how much they differ if it shrinks or grows, in s.
const SOON: f64 = 2.0;
const LATE: f64 = 0.25;
const CHANGE: f64 = 0.06;

pub(super) struct Recent {
    /// Whose name was told, and for how long.
    followed: Option<(usize, f64)>,
    /// The quickest lap that everybody knows, and since when.
    best: Option<(usize, u64, f64)>,
    /// The order, with the gaps as they stand there.
    gaps: Vec<(usize, Option<Gap>, Option<Gap>)>,
    held: f64,
    /// Numbers of cars, and how long ago they were off.
    off: Vec<(usize, f64)>,
    fight: Option<Fight>,
}

struct Fight {
    /// The one ahead and the one behind.
    pair: (usize, usize),
    soon: f64,
    late: f64,
}

impl Recent {
    pub(super) fn new() -> Recent {
        Recent { followed: None, best: None, gaps: Vec::new(), held: 0.0, off: Vec::new(), fight: None }
    }

    /// It holds the gaps of the story still.
    pub(super) fn look(&mut self, story: &mut Story, seconds: f64) {
        // Not a number is no time.
        let seconds = seconds.max(0.0);
        self.followed = match self.followed {
            Some((number, since)) if number == story.followed => Some((number, since + seconds)),
            _ => Some((story.followed, 0.0)),
        };
        self.watch_best(story, seconds);
        self.watch_fight(story, seconds);
        self.watch_off(story, seconds);
        self.hold_gaps(story, seconds);
    }

    fn watch_best(&mut self, story: &Story, seconds: f64) {
        self.best = match (self.best, story.best()) {
            (Some((_, known, _)), Some((number, ticks))) if ticks < known => Some((number, ticks, 0.0)),
            (Some((number, known, since)), Some(_)) => Some((number, known, since + seconds)),
            // The first one of all beats nobody.
            (None, Some((number, ticks))) => Some((number, ticks, BEST)),
            (_, None) => None,
        };
    }

    fn watch_fight(&mut self, story: &Story, seconds: f64) {
        let before = self.fight.take();
        let (Part::Race { .. }, Some(rival)) = (&story.part, story.rival) else { return };
        let (Some(own), Some(other)) = (story.place(story.followed), story.place(rival)) else { return };
        // Whoever is lapped doesn't fight for a place.
        if own.abs_diff(other) != 1 {
            return;
        }
        let (ahead, behind) = (&story.lines[own.min(other) - 1], &story.lines[own.max(other) - 1]);
        let is_driving = |state: State| matches!(state, State::Driving | State::Off);
        let Some(Gap::Road(gap)) = behind.to_ahead.filter(|_| is_driving(ahead.state) && is_driving(behind.state)) else { return };
        let pair = (ahead.number, behind.number);
        let known = before.filter(|before| before.pair == pair);
        if !(gap <= if known.is_some() { APART } else { CLOSE }) {
            return;
        }
        let Fight { soon, late, .. } = known.unwrap_or(Fight { pair, soon: gap, late: gap });
        let follow = |mean: f64, rate: f64| mean + (gap - mean) * (1.0 - (-rate * seconds).exp());
        self.fight = Some(Fight { pair, soon: follow(soon, SOON), late: follow(late, LATE) });
    }

    fn watch_off(&mut self, story: &mut Story, seconds: f64) {
        for (_, since) in &mut self.off {
            *since += seconds;
        }
        self.off.retain(|(_, since)| *since < OFF);
        for line in &mut story.lines {
            let known = self.off.iter_mut().find(|(number, _)| *number == line.number);
            match (line.state, known) {
                (State::Off, Some((_, since))) => *since = 0.0,
                (State::Off, None) => self.off.push((line.number, 0.0)),
                (State::Driving, Some(_)) => line.state = State::Off,
                _ => {}
            }
        }
    }

    fn hold_gaps(&mut self, story: &mut Story, seconds: f64) {
        self.held += seconds;
        let is_same = self.gaps.len() == story.lines.len()
            && self.gaps.iter().zip(&story.lines).all(|((number, to_leader, to_ahead), line)| {
                // One that has only just become known doesn't wait either.
                let is_alike = |old: &Option<Gap>, new: &Option<Gap>| match (old, new) {
                    (Some(old), Some(new)) => std::mem::discriminant(old) == std::mem::discriminant(new),
                    (old, new) => old.is_none() && new.is_none(),
                };
                *number == line.number && is_alike(to_leader, &line.to_leader) && is_alike(to_ahead, &line.to_ahead)
            });
        if is_same && self.held < HOLD {
            for ((_, to_leader, to_ahead), line) in self.gaps.iter().zip(&mut story.lines) {
                // Times don't change by themselves, so a new one is news.
                if let Some(Gap::Road(_)) = to_leader {
                    line.to_leader = *to_leader;
                }
                if let Some(Gap::Road(_)) = to_ahead {
                    line.to_ahead = *to_ahead;
                }
            }
        } else {
            self.held = 0.0;
            self.gaps = story.lines.iter().map(|line| (line.number, line.to_leader, line.to_ahead)).collect();
        }
    }

    pub(super) fn has_name(&self) -> bool {
        self.followed.is_some_and(|(_, since)| since < NAME)
    }

    /// A best lap that is news: who drove it, and its ticks.
    pub(super) fn best(&self) -> Option<(usize, u64)> {
        self.best.filter(|(_, _, since)| *since < BEST).map(|(number, ticks, _)| (number, ticks))
    }

    /// The numbers of the one ahead and the one behind, with what becomes of their gap.
    pub(super) fn fight(&self) -> Option<((usize, usize), Trend)> {
        self.fight.as_ref().map(|fight| {
            let change = fight.late - fight.soon;
            let trend = if change > CHANGE { Trend::Closing } else if change < -CHANGE { Trend::Opening } else { Trend::Steady };
            (fight.pair, trend)
        })
    }
}
