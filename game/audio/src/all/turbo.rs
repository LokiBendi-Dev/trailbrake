//! A turbo: the whistle of its wheel, and the hiss of the air that it has pressed when the driver lifts.

use super::scene::{Facts, Scene};
use super::tools::{part, share_in, wave, Chance, Filter, Ramp, CHUNK};
use math::{clamp, smooth_step};

/// In s. The wheel is light, but only the exhaust drives it, and nothing but air slows it down.
const SPOOLING: f64 = 0.45;
const COASTING: f64 = 0.9;
/// In s, in which the pressed air is gone once the throttle is closed, and in which it builds up.
const RELEASE: f64 = 0.16;
const BUILD_UP: f64 = 0.25;
/// The whistle at rest and what full speed adds, in Hz. The blades themselves pass too fast to be heard.
const PITCH: (f64, f64) = (1300.0, 4100.0);
/// How loud the whistle and the hiss are.
const WHISTLE: f64 = 0.024;
const HISS: f64 = 0.34;

pub struct Turbo {
    rate: f64,
    speed_limit: f64,
    /// Of the wheel, from 0 to 1.
    spin: f64,
    /// Of the air before the throttle, from 0 to 1.
    pressure: f64,
    turns: f64,
    pace: Ramp,
    whistle: Ramp,
    hiss: Ramp,
    valve: Filter,
}

impl Turbo {
    pub fn new(facts: &Facts, rate: f64) -> Turbo {
        Turbo {
            rate,
            speed_limit: facts.speed_limit,
            spin: 0.0,
            pressure: 0.0,
            turns: 0.0,
            pace: Ramp::default(),
            whistle: Ramp::default(),
            hiss: Ramp::default(),
            valve: Filter::new(2600.0, 0.8, rate),
        }
    }

    /// Where the wheel's speed goes in this scene, and the air's pressure by the wheel's speed.
    fn goal(&self, scene: &Scene) -> (f64, f64) {
        let share = clamp(scene.engine_speed / self.speed_limit, 0.0, 1.0);
        // The exhaust's flow drives it. The boost is held from the middle of the engine's speeds on. It goes by the
        // throttle and not by the gas, since the valve stays shut while a shift, the limiter or an aid cuts the fuel.
        let flow = scene.throttle * smooth_step(0.1, 0.65, share);
        (0.25 * share + 0.75 * flow, flow)
    }

    /// As if this scene had lasted for a while, so that nothing is left of what was before.
    pub fn begin(&mut self, scene: &Scene) {
        let (spin, flow) = self.goal(scene);
        (self.spin, self.pressure) = (spin, flow * spin);
    }

    /// Once per `CHUNK` samples.
    pub fn control(&mut self, scene: &Scene) {
        let time = CHUNK as f64 / self.rate;
        let (goal, flow) = self.goal(scene);
        self.spin += (goal - self.spin) * share_in(time, if goal > self.spin { SPOOLING } else { COASTING });
        let pressed = flow * self.spin;
        self.pressure += (pressed - self.pressure) * share_in(time, if pressed > self.pressure { BUILD_UP } else { RELEASE });

        self.pace.aim(clamp(PITCH.0 + PITCH.1 * self.spin, 0.0, 0.4 * self.rate) / self.rate);
        self.whistle.aim(WHISTLE * self.spin * smooth_step(0.15, 0.7, self.spin));
        // What is pressed and no longer wanted goes out through a valve.
        self.hiss.aim(HISS * smooth_step(0.08, 0.5, self.pressure - pressed));
    }

    pub fn next(&mut self, chance: &mut Chance) -> f64 {
        self.turns = part(self.turns + self.pace.next());
        let whistle = self.whistle.next() * wave(self.turns);
        whistle + self.hiss.next() * self.valve.next(chance.noise()).band
    }
}
