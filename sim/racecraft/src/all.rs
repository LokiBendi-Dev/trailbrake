//! Racing against drivers of the computer.
//!
//! `race` has the rules and wants an order for each car. Here is who gives them: a `Contest` asks its people for theirs,
//! and works out those of the opponents. So a race depends only on its `Start` and on what its people did, and that is
//! all that a recording needs.
//!
//! An opponent sees what a person could: where the others were 0.2 s ago, moved on by their speed. Ten times a second it
//! compares the ways through the next seconds, which are the practised line and five lanes, and takes the best one. In
//! every tick it brakes for whoever is in its way.
//!
//! Nothing here reads a clock or a file, and equal orders give equal races, which `Contest::hash` compares. If a change
//! makes opponents or rules behave differently, `ci.sh` says so and `races rules write` gives it another `RULES`. Older
//! recordings of races can't be played then.

mod circuit;
mod contest;
mod field_of;
mod future;
mod pilot;
mod rules;
mod sights;
#[cfg(test)]
mod tests;
mod ways;

pub use circuit::Circuit;
pub use contest::{Contest, Seat, Start, Tyres};
pub use field_of::field_of;
pub use rules::RULES;

use driver::Limits;

/// What the drivers reckon with of a car. All opponents drive the same one, and a player's setup hardly changes it.
#[derive(Clone, Copy, Debug)]
struct Form {
    /// Of the outline in m.
    length: f64,
    width: f64,
    /// How hard a follower counts on braking in m/s^2.
    follows: f64,
    /// Whoever moves behind another car and has to brake harder than this in m/s^2 for it has nothing left if that one
    /// brakes too.
    gentle: f64,
    /// No car slows down more than this in m/s^2, only one that hits something.
    hardest: f64,
}

/// The first two by the brakes at rest. The roadster has 10.6 m/s^2, so these are 5 and 6.
const FOLLOWS: f64 = 0.47;
const GENTLE: f64 = 0.565;
/// The hardest is what the brakes do at this speed in m/s, where downforce helps them.
const FAST: f64 = 60.0;

/// What a follower keeps from the car ahead in m.
const FOLLOW_GAP: f64 = 0.9;
/// What else it keeps in s, and how much slower than the other car it gets for each m that is missing, in 1/s: behind
/// somebody who says nothing, and behind an opponent, whose brakes are no surprise. On the grid the cars stand 8 m apart.
/// With the first pair of numbers behind everybody, each braked on the way to the first bend until it was 17 m behind the
/// next one, and whoever came from behind drove past the last of them.
const FOLLOW_GUESS: (f64, f64) = (0.3, 1.5);
const FOLLOW_TOLD: (f64, f64) = (0.15, 0.7);

impl Form {
    fn of(limits: &Limits) -> Form {
        let brakes = limits.at(0.0).brake;
        Form {
            length: limits.length,
            width: limits.width,
            follows: FOLLOWS * brakes,
            gentle: GENTLE * brakes,
            hardest: limits.at(FAST).brake,
        }
    }

    /// The most speed behind a car with this speed, whose middle is `gap` m ahead. If its future is a guess, nobody has
    /// told what it is up to.
    fn follow(&self, gap: f64, speed: f64, own: f64, is_guess: bool) -> f64 {
        let (time, slows) = if is_guess { FOLLOW_GUESS } else { FOLLOW_TOLD };
        let room = gap - self.length - FOLLOW_GAP - time * own;
        if room > 0.0 { (speed * speed + 2.0 * self.follows * room).sqrt() } else { (speed + slows * room).max(0.0) }
    }
}
