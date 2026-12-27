//! What the rev bar shows, worked out from the car's data.

use math::clamp;
use tb_types::{CarInfo, Snapshot, RPM_PER_RAD_S};

/// A driver who coasts wants no hint.
const HINT_THROTTLE: f64 = 0.3;
/// The bar goes on beyond the limiter by at least this share.
const BEYOND: f64 = 1.04;

/// The limiter counts from this share of its speed on.
const AT_LIMIT: f64 = 0.995;
/// Where each pair of lamps in the car comes on but the last, as shares of the speed at which to shift.
const STEPS: [f64; 4] = [0.80, 0.85, 0.90, 0.95];

/// The lamps for the shift, which come on in pairs from both ends to the middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ShiftRow {
    /// So many pairs, of which there is one more than this can say.
    Pairs(usize),
    /// All of them: it is time.
    Shift,
}

pub(super) struct Revs {
    /// All in revolutions per minute.
    pub(super) idle: f64,
    pub(super) limit: f64,
    /// The end of the bar, a whole number of `step`s.
    pub(super) end: f64,
    /// Between two numbers on the bar.
    pub(super) step: f64,
    /// By gear from first: where to shift up. The top gear has none.
    hints: Vec<f64>,
}

impl Revs {
    pub(super) fn of(car: &CarInfo) -> Revs {
        let limit = clamp(RPM_PER_RAD_S * car.speed_limit, 100.0, 1e5);
        let mut step = 1000.0;
        while limit * BEYOND > 10.0 * step {
            step *= 2.0;
        }
        let mut hints = Vec::new();
        for speed in &car.shift_speeds {
            hints.push(*speed * RPM_PER_RAD_S);
        }
        Revs { idle: RPM_PER_RAD_S * car.idle_speed, limit, end: (limit * BEYOND / step).ceil() * step, step, hints }
    }

    /// Whether the next gear would do better now, or the limiter is near.
    pub(super) fn wants_shift(&self, car: &Snapshot) -> bool {
        if car.gear < 1 || car.next_gear != car.gear || car.is_stalled || !(car.control.throttle > HINT_THROTTLE) {
            return false;
        }
        let index = (car.gear - 1) as usize;
        index < self.hints.len() && RPM_PER_RAD_S * car.engine_speed >= self.hints[index]
    }

    pub(super) fn is_at_limiter(&self, car: &Snapshot) -> bool {
        // The engine hangs about the limit, so a little less counts too, or the colour would flicker.
        RPM_PER_RAD_S * car.engine_speed >= AT_LIMIT * self.limit
    }

    /// What the row of lamps in the car shows. During a shift, it goes by the gear to come.
    pub(super) fn row(&self, car: &Snapshot) -> ShiftRow {
        let is_top = car.gear > self.hints.len() as i32 && car.next_gear == car.gear && !car.is_stalled;
        if self.wants_shift(car) || (is_top && self.is_at_limiter(car)) {
            return ShiftRow::Shift;
        }
        let index = (car.next_gear as i64 - 1) as usize;
        let shift = self.hints.get(index).copied().unwrap_or(AT_LIMIT * self.limit);
        let rpm = RPM_PER_RAD_S * car.engine_speed;
        ShiftRow::Pairs(STEPS.iter().filter(|step| rpm >= **step * shift).count())
    }
}
