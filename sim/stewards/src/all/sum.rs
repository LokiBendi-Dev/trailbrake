//! Sums up what the judge remembers as one number, as `race::Digest` does it for the rest of a race.
//!
//! Every struct here is taken apart by the names of all its fields, so that a new one can't be forgotten.

use super::{Known, Kind, Ruling, Seen, Stewards};

#[derive(Clone, Copy, Debug)]
pub(super) struct Sum {
    value: u64,
}

impl Sum {
    pub(super) fn add(&mut self, word: u64) {
        let mixed = (self.value ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        self.value = mixed ^ (mixed >> 32);
    }

    pub(super) fn float(&mut self, x: f64) {
        self.add(x.to_bits());
    }
}

impl Stewards {
    /// Over all that the next ticks go by, and what was ruled.
    pub fn hash(&self) -> u64 {
        // The first two never change.
        let Stewards { length: _, builds: _, time, known, pace, contacts, detours, shields, flags, rulings, count, rules_hits } = self;
        let mut sum = Sum { value: 0xcbf2_9ce4_8422_2325 };
        sum.add(*time);
        known.iter().for_each(|known| known.add_to(&mut sum));
        pace.add_to(&mut sum);
        contacts.add_to(&mut sum);
        detours.iter().for_each(|detour| detour.add_to(&mut sum));
        shields.iter().for_each(|shield| shield.add_to(&mut sum));
        flags.add_to(&mut sum);
        for Ruling { number, time, car, kind } in rulings {
            [*number as u64, *time, *car as u64].iter().for_each(|word| sum.add(*word));
            match *kind {
                Kind::Hit { ahead, speed } => {
                    sum.add(1 + ahead as u64);
                    sum.float(speed);
                }
                Kind::Gain { seconds } => {
                    sum.add(0);
                    sum.float(seconds);
                }
            }
        }
        sum.add(*count as u64 * 2 + *rules_hits as u64);
        sum.value
    }
}

impl Known {
    fn add_to(&self, sum: &mut Sum) {
        let Known { last, past, usual, own, put_back, was_off, was_at_wall, saw_yellow } = self;
        let Seen { is_there, is_racing, is_driven, epoch, metres, distance, offset, along, slide, is_off, is_at_wall } = *last;
        let bits = [is_there, is_racing, is_driven, is_off, is_at_wall];
        sum.add(bits.iter().fold(epoch, |word, bit| word * 2 + *bit as u64));
        [metres, distance, offset, along, slide, *usual, *own].iter().for_each(|x| sum.float(*x));
        past.add_to(sum);
        [put_back, was_off, was_at_wall, saw_yellow].iter().for_each(|then| sum.add(**then));
    }
}
