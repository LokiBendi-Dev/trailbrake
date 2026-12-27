//! Shows a race to the judge from outside, tick by tick.

use driver::Limits;
use race::{Fate, Phase};
use racecraft::Contest;
use stewards::{Blow, Build, Contact, Ruling, Seen, Stewards};
use tb_types::{SurfaceKind, TrackPoint};

/// Slower than this forwards in m/s, a car doesn't slide.
const SLIDES_FROM: f64 = 3.0;

pub struct Watcher {
    pub stewards: Stewards,
    /// Every contact as it was judged, and how far the car behind had come then in m.
    pub contacts: Vec<(Contact, f64)>,
    pub rulings: Vec<Ruling>,
    cars: Vec<Seen>,
    /// Who raced before the tick.
    raced: Vec<bool>,
    /// The last blow of each car, as its snapshot has it.
    last: Vec<Option<tb_types::Blow>>,
    blows: Vec<Blow>,
}

impl Watcher {
    pub fn new(contest: &Contest) -> Watcher {
        let race = contest.race();
        let mut builds = Vec::new();
        for place in 0..race.count() {
            builds.push(race.car(place).map_or(Build { length: 4.0, width: 2.0, brakes: 0.0 }, |car| {
                let limits = Limits::of(car);
                let brakes = limits.rows.iter().fold(0.0_f64, |most, row| most.max(row.brake));
                Build { length: limits.length, width: limits.width, brakes }
            }));
        }
        let count = builds.len();
        Watcher {
            stewards: Stewards::new(race.track().info().length, &builds),
            contacts: Vec::new(),
            rulings: Vec::new(),
            cars: vec![Seen::NOWHERE; count],
            raced: vec![false; count],
            last: vec![None; count],
            blows: Vec::new(),
        }
    }

    pub fn count(&self) -> usize {
        self.cars.len()
    }

    pub fn is_off(&self, place: usize) -> bool {
        self.cars[place].is_off
    }

    /// After each tick.
    pub fn see(&mut self, contest: &Contest) {
        let field = contest.field();
        let track = contest.race().track();
        self.blows.clear();
        self.blows.extend(field.together().touches().iter().map(|touch| Blow { cars: touch.cars, speed: touch.speed }));
        for (place, runner) in field.runners().iter().enumerate() {
            let races = matches!(runner.fate(), Fate::Racing);
            let raced = std::mem::replace(&mut self.raced[place], races) || races;
            let (true, Some(TrackPoint { distance, offset, .. })) = (runner.is_on_road(), runner.place()) else {
                self.cars[place] = Seen::NOWHERE;
                continue;
            };
            let snapshot = runner.snapshot();
            let velocity = snapshot.body.velocity;
            let own = snapshot.body.orientation.inverse().rotate(velocity);
            let is_on = |kind| matches!(kind, SurfaceKind::Asphalt | SurfaceKind::Kerb);
            // The car remembers its last blow against a wall or another car alike.
            let is_blow = snapshot.last_blow.is_some() && snapshot.last_blow != self.last[place];
            self.last[place] = snapshot.last_blow;
            self.cars[place] = Seen {
                is_there: true,
                is_racing: raced,
                is_driven: true,
                epoch: snapshot.epoch,
                metres: runner.progress().metres(),
                distance,
                offset,
                along: velocity.dot(track.centre(distance).forward),
                slide: if own.x.abs() > SLIDES_FROM { (own.y / own.x).abs() } else { 0.0 },
                is_off: snapshot.wheels.iter().any(|wheel| wheel.is_touching())
                    && !snapshot.wheels.iter().any(|wheel| is_on(wheel.surface)),
                is_at_wall: is_blow && !self.blows.iter().any(|blow| blow.cars.contains(&place)),
            };
        }
        if !matches!(field.phase(), Phase::Racing | Phase::Over) {
            return self.stewards.see(0, &self.cars, &self.blows);
        }
        self.stewards.see(field.time(), &self.cars, &self.blows);
        // A contact stays open for a while after it was judged, and `rulings` numbers go up.
        for contact in self.stewards.contacts().iter().filter(|contact| contact.is_judged) {
            let is_same = |known: &&(Contact, f64)| {
                known.0.time == contact.time && (known.0.behind, known.0.ahead) == (contact.behind, contact.ahead)
            };
            if self.contacts.iter().rev().find(is_same).is_none() {
                self.contacts.push((*contact, self.cars[contact.behind].metres));
            }
        }
        let told = self.rulings.last().map_or(0, |ruling| ruling.number);
        self.rulings.extend(self.stewards.rulings().iter().filter(|ruling| ruling.number > told));
    }
}
