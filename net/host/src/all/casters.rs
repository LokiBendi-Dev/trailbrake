//! Those who show the race to viewers. They have places of their own, so that no rule for drivers knows of them.
//!
//! They hear what a driver hears, and all that they can do is to be there. While no driver is, the server rests, and
//! they get a sign of life each second.

use std::collections::VecDeque;
use wire::{clean_name, News, Refusal, ToPlayer, MOST_CASTERS, MOST_NAME};

use super::gate::{Recent, PAUSE};
use super::player::Rate;
use super::{Address, Host, Leaving, Note};

pub(super) struct Caster {
    pub(super) address: Address,
    pub(super) connection: u64,
    /// From the hello, by which a repeated wish to join is known.
    pub(super) number: u64,
    /// Only for the log.
    pub(super) name: String,
    /// The last packet, in microseconds of the clock.
    pub(super) heard: u64,
    pub(super) rate: Rate,
    /// The version of the board that has arrived.
    pub(super) board: u32,
}

/// In microseconds, while the server rests.
const SIGN: u64 = 1_000_000;
/// How often a household may get into these places within `gate::PAUSE`. Those of drivers don't count.
const MOST_ENTRIES: usize = 2 * MOST_CASTERS;
/// After so many wrong codes within that time, even the right one from there has to wait.
const MOST_WRONG: usize = 5;
/// More of them aren't remembered, and the oldest goes.
const MOST_KEPT: usize = 1024;

struct WrongCode {
    time: u64,
    home: [u8; 16],
    /// From the hello.
    number: u64,
    code: String,
}

/// What the server remembers of those who asked for such a place.
pub(super) struct Door {
    entries: Recent,
    /// The oldest first.
    wrong: VecDeque<WrongCode>,
}

impl Door {
    pub(super) fn new() -> Door {
        Door { entries: Recent::new(64), wrong: VecDeque::new() }
    }

    #[cfg(test)]
    pub(super) fn remembered(&self) -> usize {
        self.entries.len() + self.wrong.len()
    }
}

/// Without telling by its time how much of it was right.
fn is_same(given: &str, code: &str) -> bool {
    let differs = given.bytes().zip(code.bytes()).fold(0, |differs, (a, b)| differs | (a ^ b));
    given.len() == code.len() && differs == 0
}

impl Host {
    /// Who broadcast.
    pub fn caster_count(&self) -> usize {
        self.casters.iter().flatten().count()
    }

    pub(super) fn caster_of(&self, is_it: impl Fn(&Caster) -> bool) -> Option<usize> {
        self.casters.iter().position(|caster| caster.as_ref().is_some_and(&is_it))
    }

    /// The caster who has this connection.
    pub(super) fn caster_from(&self, from: &Address, connection: u64) -> Option<usize> {
        self.caster_of(|caster| caster.address == *from && caster.connection == connection)
    }

    /// From somebody with a proof.
    pub(super) fn join_caster(&mut self, from: Address, number: u64, old: u64, name: &str, code: &str) {
        // The answer got lost, so the game asks again.
        if let Some(seat) = self.caster_of(|caster| caster.address == from && caster.number == number) {
            return self.accept_caster(seat);
        }
        // Whoever has the number of a connection had the code when they got it.
        if let Some(seat) = self.caster_of(|caster| old != 0 && caster.connection == old) {
            if self.may_cast(&from) {
                self.bring_back(seat, from, number);
            }
            return;
        }
        if self.settings.most_casters == 0 {
            return self.refuse(from, number, Refusal::CastersFull);
        }
        if let Some(why) = self.objection(&from, number, code) {
            return self.refuse(from, number, why);
        }
        if !self.may_cast(&from) {
            return;
        }
        let name = clean_name(name, MOST_NAME);
        if name.is_empty() {
            return self.refuse(from, number, Refusal::Name);
        }
        // A game that was started anew at the same address takes the place that it had.
        let own = self.caster_of(|caster| caster.address == from);
        let free = self.casters[..self.settings.most_casters].iter().position(|caster| caster.is_none());
        let Some(seat) = own.or(free) else { return self.refuse(from, number, Refusal::CastersFull) };
        self.dismiss(seat, Leaving::Goodbye);
        if let Some(place) = self.place_of(|player| player.address == from) {
            self.remove(place, Leaving::Goodbye);
        }
        let connection = self.keys.connection();
        self.notes.push(Note::CasterJoined { name: name.clone(), from });
        self.casters[seat] =
            Some(Caster { address: from, connection, number, name, heard: self.now, rate: Rate::new(), board: 0 });
        self.door.entries.add(self.now, from.home());
        self.signs_at = self.now;
        self.accept_caster(seat);
    }

    /// What speaks against this code. Only a wrong one counts, or else a game that keeps asking would never get in.
    fn objection(&mut self, from: &Address, number: u64, code: &str) -> Option<Refusal> {
        let wanted = self.settings.caster_code.as_ref()?;
        let (now, home) = (self.now, from.home());
        self.door.wrong.retain(|wrong| now - wrong.time < PAUSE);
        let from_there = || self.door.wrong.iter().filter(|wrong| wrong.home == home);
        // The answer isn't there yet, so the game says the same again. That is no other guess.
        if from_there().any(|wrong| wrong.number == number && wrong.code == code) {
            return Some(Refusal::Code);
        }
        if from_there().count() >= MOST_WRONG {
            self.counts.too_many += 1;
            return Some(Refusal::TooManyCodes);
        }
        if is_same(code, wanted) {
            return None;
        }
        if self.door.wrong.len() == MOST_KEPT {
            self.door.wrong.pop_front();
        }
        self.door.wrong.push_back(WrongCode { time: now, home, number, code: String::from(code) });
        Some(Refusal::Code)
    }

    fn may_cast(&mut self, from: &Address) -> bool {
        let is_allowed = self.door.entries.count(self.now, from.home()) < MOST_ENTRIES;
        self.counts.too_many += !is_allowed as u64;
        is_allowed
    }

    fn accept_caster(&mut self, seat: usize) {
        let Some(caster) = &self.casters[seat] else { return };
        let (to, number, connection) = (caster.address, caster.number, caster.connection);
        self.send(to, &ToPlayer::Accepted { number, connection, place: None, tick: self.tick });
    }

    fn bring_back(&mut self, seat: usize, from: Address, number: u64) {
        let connection = self.keys.connection();
        let Some(caster) = &mut self.casters[seat] else { return };
        (caster.address, caster.number, caster.connection) = (from, number, connection);
        (caster.heard, caster.board) = (self.now, 0);
        self.notes.push(Note::CasterBack { name: caster.name.clone() });
        self.door.entries.add(self.now, from.home());
        self.signs_at = self.now;
        self.accept_caster(seat);
    }

    /// The place is free.
    pub(super) fn dismiss(&mut self, seat: usize, why: Leaving) {
        if let Some(caster) = self.casters[seat].take() {
            self.notes.push(Note::CasterLeft { name: caster.name, why });
        }
    }

    /// All that a caster ever says after joining.
    pub(super) fn hear_caster(&mut self, seat: usize, board: u32) {
        let (now, most) = (self.now, super::door::MOST_OF_PLAYER);
        let Some(caster) = &mut self.casters[seat] else { return };
        if caster.rate.allows(now, most) {
            (caster.heard, caster.board) = (now, board);
        } else {
            self.counts.too_many += 1;
        }
    }

    pub(super) fn dismiss_silent(&mut self) {
        for seat in 0..self.casters.len() {
            let is_silent = |caster: &Caster| self.now - caster.heard >= super::phases::SILENCE;
            if self.casters[seat].as_ref().is_some_and(is_silent) {
                self.dismiss(seat, Leaving::Silent);
            }
        }
    }

    /// While no tick runs.
    pub(super) fn show_life(&mut self) {
        if self.now < self.signs_at || self.caster_count() == 0 {
            return;
        }
        self.signs_at = self.now + SIGN;
        self.post();
        for seat in 0..self.casters.len() {
            self.tell_caster(seat);
        }
    }

    pub(super) fn tell_caster(&mut self, seat: usize) {
        let Some(caster) = &self.casters[seat] else { return };
        let (to, connection, has) = (caster.address, caster.connection, caster.board);
        let news = News {
            connection,
            tick: self.tick,
            board: self.board.version(),
            margin: None,
            own: None,
            lap: tb_types::Lap::None,
            rules: wire::Rules::NONE,
            others: self.cars_but(None),
            standings: self.standings(),
        };
        if let Some(part) = self.board.part_for(connection, has) {
            self.send(to, &part);
        }
        self.send(to, &ToPlayer::News(news));
    }
}
