//! The clock of a player's game. It runs ahead of the server's, just so far that inputs come before their turn.
//! Whoever only watches sends none. Their clock runs just so far ahead that the news aren't from the future.

use wire::BLOCK;

/// How early a block should come at the least, so that the next packet may bring it as well.
pub(super) const EARLY: f64 = BLOCK as f64 + 2.0;
/// How far a caster's clock is ahead of the quickest news.
pub(super) const AHEAD: f64 = 4.0;
/// How much faster or slower the clock runs to get there, and above how many ticks it jumps.
const SLEW: f64 = 0.01;
const JUMP: f64 = 40.0;
/// Of the news that count for the clock, one in so many may come too late.
const GIVEN_UP: usize = 10;
/// News by which the clock goes, which is about two seconds.
const REMEMBERS: usize = 64;
/// Blocks for which it knows how the clock was.
const BLOCKS: usize = 256;

pub(super) struct Clock {
    /// `EARLY` or `AHEAD`.
    early: f64,
    /// Ticks that are due.
    ahead: f64,
    /// How much the clock has been moved so far, how much it had been when each block was sent, and the last margins as
    /// they would be if it hadn't been moved.
    moved: f64,
    moved_at: Vec<f64>,
    margins: Vec<f64>,
    /// Of the margins, the one that the clock goes by.
    least: Option<f64>,
}

impl Clock {
    pub(super) fn new(early: f64) -> Clock {
        Clock { early, ahead: 0.0, moved: 0.0, moved_at: vec![0.0; BLOCKS], margins: Vec::with_capacity(REMEMBERS), least: None }
    }

    /// So many milliseconds have gone by. After a long time it only jumps forward.
    pub(super) fn pass(&mut self, time: f64) {
        self.ahead += time;
        let Some(least) = self.least else { return };
        let missing = self.early - (least + self.moved).trunc();
        let change = if missing > JUMP {
            missing
        } else if missing > 0.0 {
            (SLEW * time).min(missing)
        } else if missing < -4.0 {
            // Far ahead, as after the server has stood still, it nearly stands. It never goes back.
            -((-missing - JUMP) / 1000.0).clamp(SLEW, 0.9) * time.min(1.0)
        } else {
            0.0
        };
        self.moved += change;
        self.ahead += change;
    }

    /// How many ticks are due now.
    pub(super) fn due(&self) -> u64 {
        self.ahead.max(0.0) as u64
    }

    /// The time since the last one that was taken was due, in microseconds.
    pub(super) fn behind(&self) -> u64 {
        (self.ahead.clamp(0.0, 1000.0) * 1000.0) as u64
    }

    pub(super) fn take(&mut self, ticks: u64) {
        self.ahead -= ticks as f64;
    }

    /// So many ticks are left out, for which no time has gone by.
    pub(super) fn skip(&mut self, ticks: u64) {
        self.moved += ticks as f64;
    }

    /// The block that begins with this tick goes out.
    pub(super) fn sent(&mut self, first: u64) {
        // After a jump, the first blocks are as late as they were before it, and only the last is on time.
        self.moved_at[first as usize / BLOCK % BLOCKS] = self.moved - self.ahead.floor();
    }

    /// The server says how early that block came. Its numbers can be anything.
    pub(super) fn heard(&mut self, margin: i32, first: u64) {
        let moved = self.moved_at[(first / BLOCK as u64) as usize % BLOCKS];
        self.remember(margin.clamp(-5000, 5000) as f64 - moved);
    }

    /// News of this tick have come, and here it is `now`.
    pub(super) fn arrived(&mut self, now: u64, tick: u64) {
        let margin = now as f64 - tick as f64;
        self.remember(margin.clamp(-5000.0, 5000.0) - self.moved);
    }

    /// A margin as it would be if the clock hadn't been moved.
    fn remember(&mut self, margin: f64) {
        if self.margins.len() == REMEMBERS {
            self.margins.remove(0);
        }
        self.margins.push(margin);
        let mut sorted = [0.0; REMEMBERS];
        let count = self.margins.len();
        sorted[..count].copy_from_slice(&self.margins);
        sorted[..count].sort_by(f64::total_cmp);
        // A few that came much later than the rest are given up. To wait for those would show all others further off.
        self.least = Some(sorted[count / GIVEN_UP]);
    }
}
