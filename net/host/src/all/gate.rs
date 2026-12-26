//! How many packets of strangers are answered.

use std::collections::VecDeque;

use super::player::Rate;

/// In a second: from one household, and from all.
const MOST_OF_HOME: u32 = 50;
const MOST_OF_ALL: u32 = 5000;
/// Households share these limits by chance, since each stranger's own would need memory without end.
pub(super) const HOMES: usize = 256;

/// Of what `Recent` remembers, in microseconds.
pub(super) const PAUSE: u64 = 10_000_000;

/// For one kind of packet. A single address can't use up what others need, and many made-up ones have to send a lot.
pub(super) struct Gate {
    all: Rate,
    homes: Vec<Rate>,
}

impl Gate {
    pub(super) fn new() -> Gate {
        Gate { all: Rate::new(), homes: vec![Rate::new(); HOMES] }
    }

    /// Whether one more from this household, below `HOMES`, is within the limits.
    pub(super) fn allows(&mut self, now: u64, home: usize) -> bool {
        self.homes[home % HOMES].allows(now, MOST_OF_HOME) && self.all.allows(now, MOST_OF_ALL)
    }
}

/// How often each household has done something lately.
pub(super) struct Recent {
    /// When, and who, the oldest first.
    times: VecDeque<(u64, [u8; 16])>,
    /// More aren't remembered, and the oldest goes.
    most: usize,
}

impl Recent {
    pub(super) fn new(most: usize) -> Recent {
        Recent { times: VecDeque::new(), most }
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.times.len()
    }

    pub(super) fn count(&mut self, now: u64, home: [u8; 16]) -> usize {
        self.times.retain(|(time, _)| now - time < PAUSE);
        self.times.iter().filter(|(_, of)| *of == home).count()
    }

    pub(super) fn add(&mut self, now: u64, home: [u8; 16]) {
        if self.times.len() == self.most {
            self.times.pop_front();
        }
        self.times.push_back((now, home));
    }
}
