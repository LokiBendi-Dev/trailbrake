//! What a car did in the last 4 s, one look every 40 ms.

use super::sum::Sum;

const LOOKS: usize = 100;
/// So many of them are 2 s.
pub(super) const LATE: usize = 50;

#[derive(Clone, Copy, Debug)]
pub(super) struct Look {
    pub(super) offset: f64,
    /// Its speed as a share of `Known::own`. Below 0, nobody knows.
    pub(super) share: f64,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Past {
    looks: [Look; LOOKS],
    /// Where the next one goes, over an old one if there are as many as fit.
    next: usize,
    count: usize,
}

impl Past {
    pub(super) fn add_to(&self, sum: &mut Sum) {
        let Past { looks, next, count } = self;
        // What isn't there yet is the same everywhere.
        for Look { offset, share } in &looks[..*count] {
            sum.float(*offset);
            sum.float(*share);
        }
        sum.add((next * LOOKS + count) as u64);
    }

    pub(super) fn new() -> Past {
        Past { looks: [Look { offset: 0.0, share: -1.0 }; LOOKS], next: 0, count: 0 }
    }

    pub(super) fn add(&mut self, offset: f64, along: f64, own: f64) {
        let share = if own > 1.0 { (along / own).max(0.0) } else { -1.0 };
        self.looks[self.next] = Look { offset, share };
        self.next = (self.next + 1) % LOOKS;
        self.count = (self.count + 1).min(LOOKS);
    }

    /// How it was so many looks ago, from 0 on.
    pub(super) fn ago(&self, looks: usize) -> Option<Look> {
        if looks < self.count { Some(self.looks[(self.next + LOOKS - 1 - looks) % LOOKS]) } else { None }
    }

    /// The most that it had of that speed.
    pub(super) fn most(&self) -> f64 {
        self.looks[..self.count].iter().fold(-1.0, |most, look| most.max(look.share))
    }
}
