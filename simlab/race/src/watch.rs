//! Shows a race to the judge from outside, tick by tick. So any race can be judged, also one that is driven without rules,
//! and the judge says who drove into whom, which it doesn't do in a race yet.

use driver::Limits;
use race::{Judged, Phase};
use racecraft::Contest;
use stewards::{Contact, Ruling, Stewards};

pub struct Watcher {
    judged: Judged,
    /// Every contact as it was judged, and how far the car behind had come then in m.
    pub contacts: Vec<(Contact, f64)>,
    pub rulings: Vec<Ruling>,
}

impl Watcher {
    /// Before the first tick.
    pub fn new(contest: &Contest) -> Watcher {
        let brakes = |car: &sim::Car| Limits::of(car).rows.iter().fold(0.0_f64, |most, row| most.max(row.brake));
        Watcher { judged: Judged::new(contest.race(), brakes).with_hits(), contacts: Vec::new(), rulings: Vec::new() }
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
    }
}
