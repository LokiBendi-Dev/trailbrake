//! Shows a race to the judge from outside, tick by tick. So any race can be judged, also one that is driven without rules,
//! and the judge says who drove into whom, which it doesn't do in a race yet.

use driver::Limits;
use race::{Fate, Flag, Judged, Phase};
use racecraft::Contest;
use stewards::{Contact, Ruling, Stewards};
use tb_types::SurfaceKind;

use crate::places::{Places, Shown};

pub struct Watcher {
    judged: Judged,
    /// Every contact as it was judged, and how far the car behind had come then in m.
    pub contacts: Vec<(Contact, f64)>,
    pub rulings: Vec<Ruling>,
    pub places: Places,
}

impl Watcher {
    /// Before the first tick.
    pub fn new(contest: &Contest) -> Watcher {
        let brakes = |car: &sim::Car| Limits::of(car).rows.iter().fold(0.0_f64, |most, row| most.max(row.brake));
        let reference = contest.reference();
        let race = contest.race();
        let judged = Judged::new(race, Some(&reference), brakes).with_hits();
        let lengths = (0..race.count()).map(|place| race.car(place).map_or(0.0, |car| car.body.nose - car.body.tail)).collect();
        let places = Places::new(race.track().info().length, lengths, reference);
        Watcher { judged, contacts: Vec::new(), rulings: Vec::new(), places }
    }

    pub fn stewards(&self) -> &Stewards {
        self.judged.stewards()
    }

    /// After each tick.
    pub fn see(&mut self, contest: &Contest) {
        let field = contest.field();
        let time = if matches!(field.phase(), Phase::Racing | Phase::Over) { field.time() } else { 0 };
        self.judged.see(contest.race().track(), field.runners(), field.together().touches(), time, |_| true);
        self.judged.prepare(field.runners());
        // A contact stays open for a while after it was judged, and `rulings` numbers go up.
        let stewards = self.judged.stewards();
        for contact in stewards.contacts().iter().filter(|contact| contact.is_judged) {
            let is_same = |known: &&(Contact, f64)| {
                known.0.time == contact.time && (known.0.behind, known.0.ahead) == (contact.behind, contact.ahead)
            };
            if self.contacts.iter().rev().find(is_same).is_none() {
                self.contacts.push((*contact, field.runners()[contact.behind].progress().metres()));
            }
        }
        let told = self.rulings.last().map_or(0, |ruling| ruling.number);
        self.rulings.extend(stewards.rulings().iter().filter(|ruling| ruling.number > told));
        if time > 0 {
            let cars: Vec<Shown> = (0..field.runners().len()).map(|seat| self.shown(contest, seat)).collect();
            self.places.see(time, &cars);
        }
    }

    fn shown(&self, contest: &Contest, seat: usize) -> Shown {
        let (field, runner) = (contest.field(), &contest.field().runners()[seat]);
        let (stewards, snapshot) = (self.judged.stewards(), runner.snapshot());
        let is_on = |kind| matches!(kind, SurfaceKind::Asphalt | SurfaceKind::Kerb);
        let forward = contest.race().track().centre(runner.place().map_or(0.0, |place| place.distance)).forward;
        Shown {
            is_racing: runner.is_on_road() && runner.fate() == Fate::Racing && runner.place().is_some(),
            is_home: matches!(runner.fate(), Fate::Finished(_)),
            is_off: snapshot.wheels.iter().any(|wheel| wheel.is_touching()) && !snapshot.wheels.iter().any(|wheel| is_on(wheel.surface)),
            is_solid: !stewards.is_see_through(seat),
            epoch: snapshot.epoch,
            metres: runner.progress().metres(),
            speed: snapshot.body.velocity.dot(forward),
            is_troubled: field.together().touches().iter().any(|touch| touch.cars.contains(&seat))
                || matches!(stewards.flag(seat), Flag::Yellow { .. }),
        }
    }
}
