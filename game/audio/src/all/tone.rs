//! A short tone that asks the driver to look at the display.

use super::mix::bent;
use super::tools::{self, eased, wave};
use math::clamp_finite;

/// In s: all of it, how long it takes to come and to go, and in which time it falls to a third.
const LENGTH: f64 = 0.4;
const COMES: f64 = 0.006;
const GOES: f64 = 0.1;
const FALLS: f64 = 0.16;
/// Of the tone and of the quieter one above it, in Hz.
const PITCH: f64 = 880.0;
const ABOVE: f64 = 1320.0;
/// How loud it begins, where 1 is the loudest sound there can be. One's own engine at full load has about 0.12.
const LOUDNESS: f64 = 0.16;

pub struct Tone {
    rate: f64,
    volume: f64,
    /// In s since it began, and `LENGTH` in silence.
    age: f64,
}

impl Tone {
    /// `rate` is as for `Voice`.
    pub fn new(rate: u32) -> Tone {
        let rate = rate.clamp(tools::LOWEST_RATE, tools::HIGHEST_RATE) as f64;
        Tone { rate, volume: 1.0, age: LENGTH }
    }

    /// From 0 to 4. A number that isn't finite counts as 0.
    pub fn set_volume(&mut self, volume: f64) {
        self.volume = clamp_finite(volume, 0.0, 4.0);
    }

    /// It begins with the next sample. While it sounds, this does nothing.
    pub fn ring(&mut self) {
        if self.age >= LENGTH {
            self.age = 0.0;
        }
    }

    /// Adds it to `samples`, in which everything else already is.
    pub fn play(&mut self, samples: &mut [f32]) {
        for sample in samples {
            if self.age >= LENGTH {
                return;
            }
            let shape = eased(self.age / COMES) * eased((LENGTH - self.age) / GOES) * (-self.age / FALLS).exp();
            let tone = wave(self.age * PITCH) + 0.4 * wave(self.age * ABOVE);
            *sample = bent(*sample as f64 + LOUDNESS * self.volume * shape * tone) as f32;
            self.age += 1.0 / self.rate;
        }
    }
}
