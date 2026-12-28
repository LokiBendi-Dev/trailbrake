//! When a tick is due, and where between two ticks the picture is. All times are in microseconds since the session
//! began. Nothing here reads a clock, so that the tests can make up the time.

/// Between two ticks.
pub(super) const TICK: u64 = 1000;
/// A thread that is further behind than this many ticks gives them up.
const MOST_DEBT: u64 = 20;
/// How late the thread wakes as a rule. Linux may let a sleep run over by 50 us, and waking takes a few more.
pub(super) const WAKING: u64 = 60;

/// The ticks' schedule. It doesn't drift, since a tick that comes late doesn't move the ones after it.
pub(super) struct Clock {
    due: u64,
    pub(super) dropped: u64,
}

impl Clock {
    pub(super) fn new(now: u64) -> Clock {
        Clock { due: now + TICK, dropped: 0 }
    }

    /// Forgets what was due, and waits a full tick from now.
    pub(super) fn restart(&mut self, now: u64) {
        self.due = now + TICK;
    }

    /// When the next tick is due. It may be in the past.
    pub(super) fn due(&self) -> u64 {
        self.due
    }

    /// Takes the next tick if it is due, and gives the time that it was due at.
    pub(super) fn take(&mut self, now: u64) -> Option<u64> {
        if now < self.due {
            return None;
        }
        let behind = (now - self.due) / TICK;
        if behind > MOST_DEBT {
            self.dropped += behind;
            self.due += behind * TICK;
        }
        let at = self.due;
        self.due += TICK;
        Some(at)
    }
}

/// How far the picture is from the tick before the latest to the latest, which was due at `latest_at`.
///
/// The picture shows the world one tick and `WAKING` late. A tick that comes `WAKING` after it was due is then
/// published just when the picture has reached the tick before it, so the picture never has to wait or jump. One that
/// comes earlier or later than that puts the picture off by the difference, and only until the tick is there.
pub(super) fn share(now: u64, latest_at: u64) -> f64 {
    let since = now.saturating_sub(latest_at + WAKING);
    since.min(TICK) as f64 / TICK as f64
}

/// The ticks that are kept for `Session::read_all_at`, so it can go back by almost as many ms.
pub(super) const KEPT: usize = 24;

/// The same for a picture of the world as it was at `then`, from the tick before the one that was due at `latest_at` to that one.
/// `ticks` is how many lie between the two.
pub(super) fn share_at(then: u64, latest_at: u64, ticks: u64) -> f64 {
    let span = ticks.clamp(1, KEPT as u64) * TICK;
    let rest = latest_at.saturating_sub(then).min(span);
    1.0 - rest as f64 / span as f64
}

/// How far a picture is behind the world by the time that one sees it, for a headset, which says when that will be. All times
/// are in seconds.
///
/// The world has to move by as much as passes between two pictures as they are seen, however unevenly the game wakes for them.
/// So this stays the same, long enough for the ticks to be there, and changes only slowly with how long pictures take.
#[derive(Clone, Copy, Debug)]
pub struct Lag {
    /// `None` until the first picture.
    behind: Option<f64>,
    /// So many pictures in a row didn't fit.
    misfits: u32,
    /// And so many left too little.
    late: u32,
}

/// The world is this much older than the moment at which the game works on the picture, as a rule. That is two ticks and the
/// time for one that comes late.
const SPARE: f64 = 0.003;
/// How much the lag may change in each second.
const DRIFT: f64 = 0.001;
/// If so many pictures in a row are further off than this, pictures take another time than before.
const MISFIT: f64 = 0.004;
const MISFITS: u32 = 30;
/// The same for those that leave less than this for the ticks to be there. Such pictures aren't even anyway.
const LEAST: f64 = 0.0015;
const LATE_ONES: u32 = 5;
/// After a longer time without a picture, there is no even motion to keep up.
const STALL: f64 = 0.1;

impl Lag {
    pub const NEW: Lag = Lag { behind: None, misfits: 0, late: 0 };

    /// How far behind the present the picture has to be that one sees in `seen_in`. The last one was `frame_time` ago.
    pub fn behind(&mut self, seen_in: f64, frame_time: f64) -> f64 {
        let wanted = seen_in + SPARE;
        let kept = match self.behind {
            Some(kept) if frame_time < STALL => {
                let counted = |before: u32, is_one: bool| if is_one { before.saturating_add(1) } else { 0 };
                self.misfits = counted(self.misfits, (wanted - kept).abs() > MISFIT);
                self.late = counted(self.late, kept - seen_in < LEAST);
                if self.misfits > MISFITS || self.late > LATE_ONES {
                    (self.misfits, self.late) = (0, 0);
                    wanted
                } else {
                    let most = DRIFT * frame_time.max(0.0);
                    kept + (wanted - kept).clamp(-most, most)
                }
            }
            _ => wanted,
        };
        self.behind = Some(kept);
        (kept - seen_in).clamp(0.0, (KEPT - 2) as f64 * TICK as f64 * 1e-6)
    }
}
