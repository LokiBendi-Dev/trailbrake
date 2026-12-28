//! Places that were won off the road, as docs/RACE-RULES.md counts them in section 9. They are only listed so far.

use race::Reference;

/// Nobody was hit, or saw a yellow flag, for so many ticks before.
const BEFORE: u64 = 2_000;
/// In m after coming back, as for the time that was gained.
const AFTER: f64 = 100.0;
/// Whoever drives at less than this share of the reference is held up by something.
const FREE: f64 = 0.5;

/// A car after a tick.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    /// It races, and is on the road or beside it.
    pub is_racing: bool,
    /// It has come home, and so races no more.
    pub is_home: bool,
    /// No wheel is on the road.
    pub is_off: bool,
    pub is_solid: bool,
    pub epoch: u64,
    /// Since the line at the start of the race.
    pub metres: f64,
    /// In m/s along the track.
    pub speed: f64,
    /// It touched another car in this tick, or was shown a yellow flag.
    pub is_troubled: bool,
}

/// One place that was won.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Won {
    pub car: usize,
    pub from: usize,
    /// Where it left the road in m, and when that was judged in ticks.
    pub at: f64,
    pub time: u64,
    /// How far the other one was ahead before, and behind when it came back, in m.
    pub before: f64,
    pub after: f64,
}

#[derive(Clone, Debug)]
struct Spell {
    /// Where it came back.
    back: Option<f64>,
    /// Those that it may still have won a place from.
    passed: Vec<Won>,
}

pub struct Places {
    /// Of the track, and of each car, in m.
    length: f64,
    lengths: Vec<f64>,
    reference: Reference,
    pub last: Vec<Shown>,
    /// The tick in which each was last troubled.
    troubles: Vec<Option<u64>>,
    spells: Vec<Option<Spell>>,
    pub won: Vec<Won>,
}

impl Places {
    pub fn new(length: f64, lengths: Vec<f64>, reference: Reference) -> Places {
        let count = lengths.len();
        Places { length, lengths, reference, last: Vec::new(), troubles: vec![None; count], spells: vec![None; count], won: Vec::new() }
    }

    /// After each tick since the lights went out.
    pub fn see(&mut self, time: u64, cars: &[Shown]) {
        for (trouble, _) in self.troubles.iter_mut().zip(cars).filter(|(_, car)| car.is_troubled) {
            *trouble = Some(time);
        }
        if self.last.len() == cars.len() {
            for car in 0..cars.len() {
                self.follow(car, time, cars);
            }
        }
        self.last = cars.to_vec();
    }

    fn follow(&mut self, car: usize, time: u64, cars: &[Shown]) {
        let (last, now) = (self.last[car], cars[car]);
        // At the line it is judged as it is then.
        let is_end = now.is_home && last.is_racing;
        if !(now.is_racing || is_end) || now.epoch != last.epoch {
            self.spells[car] = None;
            return;
        }
        // Whoever leaves the road again within the 100 m may win a place from others than before.
        if now.is_off && now.is_racing && self.spells[car].as_ref().is_none_or(|spell| spell.back.is_some()) {
            let rival = |other: &usize| {
                let before = self.last[*other].metres - last.metres;
                *other != car && before > self.gap(car, *other)
            };
            let won = |other: usize| Won { car, from: other, at: last.metres, time, before: self.last[other].metres - last.metres, after: 0.0 };
            let ahead: Vec<Won> = (0..cars.len()).filter(rival).map(won).collect();
            let spell = self.spells[car].get_or_insert(Spell { back: None, passed: Vec::new() });
            for won in ahead {
                if spell.passed.iter().all(|known| known.from != won.from) {
                    spell.passed.push(won);
                }
            }
        }
        let Some(mut spell) = self.spells[car].take() else { return };
        if now.is_off {
            spell.back = None;
        }
        let gap = |won: &Won| now.metres - cars[won.from].metres - self.gap(car, won.from);
        if spell.back.is_none() {
            // Until it is back, the first tick on the road included.
            spell.passed.retain(|won| self.is_free(won.from, &cars[won.from]) && !self.is_troubled(car, time) && !self.is_troubled(won.from, time));
            if !now.is_off || is_end {
                spell.back = Some(now.metres);
                spell.passed.retain(|won| gap(won) > 0.0);
                spell.passed.iter_mut().for_each(|won| won.after = now.metres - cars[won.from].metres);
            }
        }
        if is_end || spell.back.is_some_and(|back| now.metres >= back + AFTER) {
            spell.passed.retain(|won| gap(won) > 0.0);
            self.won.extend(spell.passed.iter().map(|won| Won { time, ..*won }));
        } else {
            self.spells[car] = Some(spell);
        }
    }

    /// The length of a car, between the middles of these two.
    fn gap(&self, a: usize, b: usize) -> f64 {
        0.5 * (self.lengths[a] + self.lengths[b])
    }

    fn is_troubled(&self, car: usize, time: u64) -> bool {
        self.troubles[car].is_some_and(|then| time - then <= BEFORE)
    }

    /// It drives on the road as if nothing were in its way.
    fn is_free(&self, car: usize, now: &Shown) -> bool {
        let times = &self.reference.times[self.reference.kinds[car]];
        let piece = (now.metres.rem_euclid(self.length) / self.length * times.len() as f64) as usize % times.len();
        let speed = self.length / times.len() as f64 / times[piece];
        now.is_racing && !now.is_off && now.is_solid && now.epoch == self.last[car].epoch && now.speed >= FREE * speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Car 1 begins 20 m ahead at 30 m/s, where the reference has 40. Car 0 drives at this speed, and is off the road from
    /// 1 to 3 s. Before each tick, a car may be changed.
    fn won(speed: f64, change: impl Fn(u64, &mut [Shown])) -> Vec<Won> {
        let car = Shown { is_racing: true, is_home: false, is_off: false, is_solid: true, epoch: 0, metres: -30.0, speed, is_troubled: false };
        let mut cars = [car, Shown { metres: -10.0, speed: 30.0, ..car }];
        let mut places = Places::new(1_000.0, vec![4.0; 2], Reference { times: vec![vec![0.5; 50]], kinds: vec![0, 0] });
        for time in 1..=9_000 {
            cars[0].is_off = (1_000..3_000).contains(&time);
            cars.iter_mut().for_each(|car| car.is_troubled = false);
            change(time, &mut cars);
            cars.iter_mut().for_each(|car| car.metres += 0.001 * car.speed);
            places.see(time, &cars);
        }
        places.won
    }

    #[test]
    fn a_place_that_was_won_off_the_road() {
        // 25 m better in 3 s, so 5 m ahead then. The 100 m later on take 2.6 s.
        let found = won(38.4, |_, _| {});
        assert!(found.len() == 1 && (found[0].car, found[0].from) == (0, 1) && found[0].at.abs() < 9.0);
        assert!((found[0].before - 11.6).abs() < 0.1 && (found[0].after - 5.2).abs() < 0.1);
        // Back for a moment before it was past, and at the line before the 100 m are over.
        let again = won(38.4, |time, cars| cars[0].is_off &= !(1_020..1_070).contains(&time));
        assert!(again.len() == 1 && (again[0].before - 11.0).abs() < 0.3);
        let home = |at: u64| won(38.4, move |time, cars| (cars[0].is_racing, cars[0].is_home) = (time < at, time >= at)).len();
        assert!(home(3_500) == 1 && home(2_900) == 1 && home(1_500) == 0);
        // Out of the race it has none.
        assert!(won(38.4, |time, cars| cars[0].is_racing = time < 3_500).is_empty());
        // Beside it when it came back, and past it only afterwards.
        assert!(won(37.5, |_, _| {}).is_empty());
        // Beside it before.
        assert!(won(38.4, |time, cars| if time == 1 { cars[1].metres = -19.0 }).is_empty());
        // The other one is by again within the 100 m.
        assert!(won(38.4, |time, cars| if time == 3_500 { cars[1].speed = 50.0 }).is_empty());
    }

    /// Why `races car touring judge Cut` fails: a gain in time and a place are two things. Somebody who gets by on the road
    /// first, since the other one brakes for the way round, wins nothing on the grass, however quick they are there. And
    /// behind a slow car, a place can be won in more time than the reference needs.
    #[test]
    fn a_gain_in_time_is_no_place_and_a_place_no_gain_in_time() {
        const REFERENCE: f64 = 40.0;
        let already_by = |time: u64, cars: &mut [Shown]| if time == 900 { cars[1].metres = cars[0].metres - 7.0 };
        assert!(won(REFERENCE + 5.0, |_, _| {}).len() == 1 && won(REFERENCE + 5.0, already_by).is_empty());
        assert!(won(REFERENCE - 1.6, |_, _| {}).len() == 1);
    }

    #[test]
    fn nobody_else_was_in_trouble() {
        let found = |change: &dyn Fn(&mut [Shown]), at: u64| won(38.4, |time, cars| if time == at { change(cars) }).len();
        // From 2 s before on.
        for (car, at) in [(0, 10), (1, 10), (1, 2_900)] {
            assert_eq!(found(&|cars| cars[car].is_troubled = true, at), 0);
        }
        assert_eq!(found(&|cars| cars[1].is_troubled = true, 3_100), 1);
        let late = |at: u64| {
            won(30.0, |time, cars| {
                cars[0].is_off = (4_000..6_000).contains(&time);
                cars[0].speed = if time < 4_000 { 30.0 } else { 45.0 };
                cars[1].is_troubled = time == at;
            })
        };
        assert!(late(2_010).is_empty() && late(1_990).len() == 1);
        let changes: [&dyn Fn(&mut [Shown]); 5] = [
            &|cars| cars[1].is_off = true,
            &|cars| cars[1].is_solid = false,
            &|cars| cars[1].is_racing = false,
            &|cars| cars[1].epoch += 1,
            &|cars| cars[1].speed = 19.0,
        ];
        assert!(changes.iter().all(|change| found(change, 2_000) == 0));
        // Its own way back onto the road was no driving.
        assert_eq!(found(&|cars| cars[0].epoch += 1, 2_000), 0);
    }
}
