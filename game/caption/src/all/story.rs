//! What there is to tell of a race at one moment.

use math::Vec3;
use tb_types::{AxleInfo, LapTime, Snapshot};

#[derive(Clone, Debug, PartialEq)]
pub struct Story {
    /// The track's or the server's name.
    pub title: String,
    pub part: Part,
    /// From the first to the last.
    pub lines: Vec<Line>,
    /// The number of the car in the picture.
    pub followed: usize,
    /// The number of the one that it fights with.
    pub rival: Option<usize>,
    /// The car in the picture itself. `None` while it isn't on the road.
    pub car: Option<Driven>,
    /// Of the car in the picture.
    pub sectors: Vec<Sector>,
    /// Of the lap that it is on, in ticks, if the lap has a time.
    pub lap_time: Option<u64>,
}

/// What is going on.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// Before a race, with what comes next, such as `RACE IN 1:20`.
    Practice(String),
    /// The five lamps, of which so many are red.
    Lights(u32),
    Race {
        /// The leader's, from 1 on, of `laps`.
        lap: u32,
        laps: u32,
        /// The lamps have just gone out.
        is_start: bool,
        /// Somebody has won.
        is_won: bool,
    },
    Results,
}

/// One car.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// It stays the same as long as the car is there.
    pub number: usize,
    pub name: String,
    /// Of its paint, in linear light.
    pub colour: [f32; 3],
    pub state: State,
    /// Behind the first one, and behind the one ahead. `None` if nobody knows.
    pub to_leader: Option<Gap>,
    pub to_ahead: Option<Gap>,
    pub last: Option<LapTime>,
    /// The quickest valid lap in ticks.
    pub best: Option<u64>,
    /// In the world. `None` while it isn't on the road.
    pub place: Option<Vec3>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Driving,
    /// Beside the track, or waiting there to be put back.
    Off,
    /// With its time, in ticks since the start, and how many laps it lacks.
    Finished { ticks: u64, laps_down: u32 },
    Out,
    /// Nobody hears from its driver.
    Away,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gap {
    /// In s, on the road.
    Road(f64),
    /// In ticks, between two times.
    Time(u64),
    Laps(u32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Driven {
    pub latest: Snapshot,
    pub front: AxleInfo,
    pub rear: AxleInfo,
}

/// One sector's time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sector {
    pub ticks: u64,
    /// The quickest of all cars before this one, in ticks.
    pub best: Option<u64>,
    pub rank: Rank,
    /// Of the lap before, until the car has driven this sector again.
    pub is_old: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rank {
    /// Nobody was quicker.
    Best,
    /// This driver never was.
    Own,
    None,
}

impl Story {
    pub fn line(&self, number: usize) -> Option<&Line> {
        self.lines.iter().find(|line| line.number == number)
    }

    /// From 1 on.
    pub fn place(&self, number: usize) -> Option<usize> {
        self.lines.iter().position(|line| line.number == number).map(|index| index + 1)
    }

    /// The quickest lap of all, with who drove it.
    pub fn best(&self) -> Option<(usize, u64)> {
        self.lines.iter().filter_map(|line| line.best.map(|best| (line.number, best))).min_by_key(|(_, best)| *best)
    }
}
