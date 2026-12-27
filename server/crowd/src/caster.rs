//! One who broadcasts: a socket, and the guest's side of the connection. They drive nothing, and look at all cars.

use std::fmt;
use std::sync::Arc;
use std::thread::sleep;
use std::time::{Duration, Instant};

use guest::{Guest, Request, Stage, To};
use link::{Line, Place};
use tb_types::ControlInput;
use wire::{Role, MOST_BYTES};

use super::player::{version, work, World, WORK, WORK_A_TICK};

/// In microseconds: all players have joined by then, and the first of them leaves so long before the end.
const JOINING: u64 = 3_000_000;
const LEAVING: u64 = 1_000_000;

pub struct Report {
    name: String,
    stage: Stage,
    lost: u32,
    /// Of the time in which all play, the share in which all cars were there.
    seen: f64,
    /// Sectors that players have driven, by the board.
    sectors: u64,
    /// In bytes a second.
    sent: f64,
    received: f64,
    /// The most ticks that cars were carried on.
    carried: u64,
}

impl Report {
    pub const HEAD: &'static str = "caster    end      lost  all cars seen  sectors  kB/s out  in  carried";

    pub fn is_good(&self) -> bool {
        self.stage == Stage::Online && self.lost == 0 && self.seen > 0.99
    }
}

impl fmt::Display for Report {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            to,
            "{:9} {:8} {:4} {:12.1} % {:8} {:9.2} {:3.0} {:5} ms",
            self.name,
            if self.stage == Stage::Online { String::from("online") } else { format!("{:?}", self.stage) },
            self.lost,
            100.0 * self.seen,
            self.sectors,
            self.sent / 1000.0,
            self.received / 1000.0,
            self.carried
        )
    }
}

/// `cars` are on the road.
pub fn cast(world: &World, place: &Place, number: usize, time: Duration, code: String, cars: usize) -> Result<Report, String> {
    let line = Line::open(place)?;
    let name = format!("Caster {}", number + 1);
    let request = Request { name: name.clone(), version: version(), car: world.car.clone(), track: world.track_name.clone(), content: world.content, role: Role::Caster(code) };
    let start = Instant::now();
    let micros = || start.elapsed().as_micros() as u64;
    let common = guest::World { garage: world.garage.clone(), track: Arc::clone(&world.track) };
    let mut guest = Guest::new(request, common, link::secret(), 0);
    let (mut sent, mut received, mut lost, mut looks, mut whole, mut sectors) = (0.0, 0.0, 0, 0u64, 0u64, 0);
    let (mut bytes, mut stage, mut splits) = ([0; MOST_BYTES], Stage::Asking, [0; wire::MOST_PLAYERS]);
    while start.elapsed() < time {
        while let Some((length, from)) = line.receive(&mut bytes) {
            received += length as f64;
            guest.hear(micros(), from, &bytes[..length]);
        }
        let now = micros();
        for _ in 0..guest.pass(now) {
            guest.drive(&ControlInput::NONE);
            work(&mut guest, WORK_A_TICK);
        }
        work(&mut guest, WORK);
        if guest.stage() != &stage {
            stage = guest.stage().clone();
            lost += (stage == Stage::Lost) as u32;
        }
        if now > JOINING && now + LEAVING < time.as_micros() as u64 {
            looks += 1;
            whole += (guest.others().filter(|car| car.visibility == 1.0).count() == cars) as u64;
        }
        for entry in guest.board().iter().flat_map(|board| &board.players) {
            let (count, before) = (entry.sectors.as_slice().len(), &mut splits[entry.place as usize]);
            sectors += (count > *before) as u64;
            *before = count;
        }
        for (to, bytes) in guest.take_packets() {
            sent += bytes.len() as f64;
            line.send(if let To::One(i) = to { Some(i) } else { None }, &bytes);
        }
        sleep(Duration::from_micros(700));
    }
    let seconds = start.elapsed().as_secs_f64();
    let carried = guest.counts().carried;
    guest.leave();
    for (to, bytes) in guest.take_packets() {
        line.send(if let To::One(i) = to { Some(i) } else { None }, &bytes);
    }
    let seen = whole as f64 / looks.max(1) as f64;
    Ok(Report { name, stage, lost, seen, sectors, sent: sent / seconds, received: received / seconds, carried })
}
