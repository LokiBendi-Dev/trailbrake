//! Who drove into whose back.

use super::sum::Sum;
use super::past::LATE;
use super::{since, Blow, Build, Kind, Known, Seen, Stewards, MOST_CARS};

/// The softest blow that is judged in m/s, and one that is as hard as what the harder braking car loses in so many s.
/// Online, others are shown carried on by nearly that long, and braking alone makes that error.
const LEAST: f64 = 3.0;
const CARRIED: f64 = 0.25;
/// Their middles are more than this share of a car's length apart along the track, and less than so many m across it.
const BEHIND: f64 = 0.7;
const ACROSS: f64 = 1.5;
/// Two cars were beside each other if their middles were nearer than this share of a length.
const BESIDE: f64 = 0.8;
/// The car ahead came towards the other one's way by more than this in m, from more than this share of its width beside.
const CAME: f64 = 0.7;
const ASIDE: f64 = 0.85;
/// As a share of its speed forwards: 12 degrees.
const SLIDES: f64 = 0.21;
/// The car ahead stands or creeps, in m/s.
const CREEPS: f64 = 5.0;
/// It was slower than this share of what others drive there. Or in the last 4 s it lost more than this share of what it
/// drove there itself a lap earlier: whoever always brakes a bit early does so for no trick.
const SLOW: f64 = 0.8;
const DROP: f64 = 0.02;
/// In ticks. The last two are how long the blows of a pair belong together, and when the hardest one is judged at last.
const START: u64 = 8_000;
const LATELY: u64 = 2_000;
const PUSHED: u64 = 1_500;
const SETTLED: u64 = 3_000;
const TOGETHER: u64 = 1_000;
const AT_LAST: u64 = 3_000;
/// More at a time aren't judged.
const MOST_OPEN: usize = 16;

/// Why a contact is a racing incident.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Excuse {
    Soft,
    /// Just after the start, or one of them didn't race.
    NotRacing,
    /// Nobody steered one of them.
    NotDriven,
    /// Side by side, or corner to corner.
    Beside,
    WereBeside,
    /// The car ahead moved over.
    MovedOver,
    /// It was off the road, at a wall, sliding, creeping, or had just been put back.
    InTrouble,
    /// It braked, or drove slower than others do there.
    Slowed,
    /// Fewer than two others have driven there yet, so nobody knows what is usual.
    Unknown,
    /// A third car hit one of them.
    Pushed,
    Yellow,
}

/// All blows between two cars, until they haven't touched for 1 s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    pub behind: usize,
    pub ahead: usize,
    /// Of the hardest blow in m/s, and since the lights went out in ticks.
    pub speed: f64,
    pub time: u64,
    /// Of the hardest blow. `None` is a clear case.
    pub excuse: Option<Excuse>,
    /// Whether it was judged for good.
    pub is_judged: bool,
    last: u64,
}

#[derive(Clone, Debug)]
pub(super) struct Contacts {
    open: Vec<Contact>,
    /// When any two cars last hit each other, and were last beside each other. The lower number comes first.
    hits: [[u64; MOST_CARS]; MOST_CARS],
    beside: [[u64; MOST_CARS]; MOST_CARS],
}

impl Contacts {
    pub(super) fn add_to(&self, sum: &mut Sum) {
        let Contacts { open, hits, beside } = self;
        for Contact { behind, ahead, speed, time, excuse, is_judged, last } in open {
            let excuse = excuse.map_or(0, |excuse| 1 + excuse as u64);
            let words = [*behind as u64, *ahead as u64, speed.to_bits(), *time, excuse, *is_judged as u64, *last];
            words.iter().for_each(|word| sum.add(*word));
        }
        sum.add(open.len() as u64);
        hits.iter().chain(beside).flatten().for_each(|then| sum.add(*then));
    }

    pub(super) fn new() -> Contacts {
        let never = [[0; MOST_CARS]; MOST_CARS];
        Contacts { open: Vec::with_capacity(MOST_OPEN), hits: never, beside: never }
    }

    pub(super) fn open(&self) -> &[Contact] {
        &self.open
    }

    /// When the car last touched another one.
    pub(super) fn last_hit(&self, car: usize) -> u64 {
        self.last_hit_without(car, car)
    }

    fn last_hit_without(&self, car: usize, without: usize) -> u64 {
        let others = (0..MOST_CARS).filter(|&other| other != without && other != car);
        others.map(|other| self.hits[car.min(other)][car.max(other)]).max().unwrap_or(0)
    }
}

impl Stewards {
    /// The blows of a tick, and which contacts are over. A car's own ruling goes to its place in `rulings`.
    pub(super) fn judge_contacts(&mut self, cars: &[Seen], blows: &[Blow], rulings: &mut [Option<Kind>; MOST_CARS]) {
        let (time, count) = (self.time, self.known.len());
        let is_pair = |blow: &&Blow| blow.cars[0] != blow.cars[1] && blow.cars.iter().all(|&car| car < count);
        for blow in blows.iter().filter(is_pair) {
            let [a, b] = blow.cars;
            self.contacts.hits[a.min(b)][a.max(b)] = time;
        }
        for blow in blows.iter().filter(is_pair) {
            self.judge_blow(cars, blow);
        }
        if time % 20 == 0 {
            self.look_beside();
        }
        for contact in &mut self.contacts.open {
            let is_over = time - contact.last >= TOGETHER || time - contact.time >= AT_LAST;
            // Two at once by the same car are told as one.
            if is_over && !contact.is_judged {
                contact.is_judged = true;
                if contact.excuse.is_none() {
                    rulings[contact.behind] = Some(Kind::Hit { ahead: contact.ahead, speed: contact.speed });
                }
            }
        }
        // It stays for one more tick, so that whoever asks after each tick sees what became of it.
        self.contacts.open.retain(|contact| time - contact.last <= TOGETHER);
    }

    fn look_beside(&mut self) {
        for a in 0..self.known.len() {
            for b in a + 1..self.known.len() {
                let (one, other) = (&self.known[a].last, &self.known[b].last);
                let near = BESIDE * self.mean_length(a, b);
                if one.is_there && other.is_there && self.between(one.distance, other.distance).abs() < near {
                    self.contacts.beside[a][b] = self.time;
                }
            }
        }
    }

    fn mean_length(&self, a: usize, b: usize) -> f64 {
        0.5 * (self.builds[a].length + self.builds[b].length)
    }

    fn judge_blow(&mut self, cars: &[Seen], blow: &Blow) {
        let [a, b] = blow.cars;
        let away = self.between(self.known[a].last.distance, self.known[b].last.distance);
        let (behind, ahead) = if away >= 0.0 { (a, b) } else { (b, a) };
        let is_same = |contact: &Contact| {
            (contact.behind, contact.ahead) == (a, b) || (contact.behind, contact.ahead) == (b, a)
        };
        let at = self.contacts.open.iter().position(is_same);
        if let Some(at) = at {
            let contact = &mut self.contacts.open[at];
            contact.last = self.time;
            // A harder blow counts, also after a light one that was no one's fault for good.
            if contact.is_judged && contact.excuse.is_none() || !(blow.speed > contact.speed) {
                return;
            }
        }
        // One that finished before this tick races no more.
        let is_racing = [behind, ahead].iter().all(|&car| cars.get(car).is_some_and(|now| now.is_racing));
        let excuse = if is_racing { self.excuse(behind, ahead, away.abs(), blow.speed) } else { Some(Excuse::NotRacing) };
        let (speed, time) = (blow.speed, self.time);
        let contact = Contact { behind, ahead, speed, time, excuse, is_judged: false, last: time };
        match at {
            Some(at) => self.contacts.open[at] = contact,
            None if self.contacts.open.len() < MOST_OPEN => self.contacts.open.push(contact),
            None => {}
        }
    }

    /// Why `behind` isn't to blame, by how both were before the blow.
    fn excuse(&self, behind: usize, ahead: usize, gap: f64, speed: f64) -> Option<Excuse> {
        let time = self.time;
        let (one, other): (&Known, &Known) = (&self.known[behind], &self.known[ahead]);
        let (its, builds) = (&other.last, [&self.builds[behind], &self.builds[ahead]]);
        let brakes = |build: &Build| if build.brakes > 0.0 { build.brakes } else { 0.0 };
        if !(speed >= LEAST.max(CARRIED * brakes(builds[0]).max(brakes(builds[1])))) {
            return Some(Excuse::Soft);
        }
        let races = |car: &Known| car.last.is_there && car.last.is_racing;
        if time < START || !races(one) || !races(other) {
            return Some(Excuse::NotRacing);
        }
        if !one.last.is_driven || !its.is_driven {
            return Some(Excuse::NotDriven);
        }
        if since(time, one.saw_yellow) < SETTLED || since(time, other.saw_yellow) < SETTLED {
            return Some(Excuse::Yellow);
        }
        let across = its.offset - one.last.offset;
        if !(gap > BEHIND * self.mean_length(behind, ahead) && across.abs() < ACROSS) {
            return Some(Excuse::Beside);
        }
        if since(time, self.contacts.beside[behind.min(ahead)][behind.max(ahead)]) < LATELY {
            return Some(Excuse::WereBeside);
        }
        let is_settled = [other.was_off, other.was_at_wall, other.put_back, one.put_back].iter().all(|&then| since(time, then) >= SETTLED);
        if !is_settled || !(its.slide < SLIDES && its.along > CREEPS) {
            return Some(Excuse::InTrouble);
        }
        let third = [self.contacts.last_hit_without(behind, ahead), self.contacts.last_hit_without(ahead, behind)];
        if third.iter().any(|&then| since(time, then) < PUSHED) {
            return Some(Excuse::Pushed);
        }
        if has_moved_over(one, other, ASIDE * builds[1].width) {
            return Some(Excuse::MovedOver);
        }
        if !(other.usual > 1.0 && other.own > 1.0) {
            return Some(Excuse::Unknown);
        }
        let share = its.along / other.own;
        // Whoever is as quick as then hasn't braked for nothing, even if it was quicker before.
        if its.along < SLOW * other.usual || other.past.most().min(1.0) - share > DROP {
            return Some(Excuse::Slowed);
        }
        None
    }
}

/// Whether the car ahead was beside the way of the other one in the last 2 s, and came towards it.
fn has_moved_over(behind: &Known, ahead: &Known, aside: f64) -> bool {
    (0..LATE).any(|ago| {
        let (Some(one), Some(other)) = (behind.past.ago(ago), ahead.past.ago(ago)) else { return false };
        let (side, moved) = (other.offset - one.offset, ahead.last.offset - other.offset);
        side.abs() > aside && -side.signum() * moved > CAME
    })
}
