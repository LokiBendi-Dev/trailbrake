//! What a track's `.scene` file says about the things beside it. Nobody drives by it: `.track` has the walls that stop a
//! car, and this is only how they look. Recordings hold the hash of `.track`, so none of it may go in there.

use tb_text::{Reader, Row, TextError};
use track::parts::{Range, side_of};

/// What a wall looks like. The face of each one is where a car touches it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Barrier {
    Concrete,
    /// Three beams of steel above each other.
    Rail,
    Tyres,
}

/// Along one side of the track.
#[derive(Clone, Copy, Debug)]
pub(super) struct Along {
    pub range: Range,
    pub side: usize,
    pub value: f64,
}

/// A place beside the track.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub at: f64,
    pub side: usize,
}

/// The default is for a track without such a file: walls of concrete, and nothing else.
#[derive(Clone, Debug, Default)]
pub struct Scene {
    /// The value is 1 for a rail and 2 for tyres.
    pub(super) barriers: Vec<Along>,
    /// Of wire, on the walls. The value is their height in m.
    pub(super) fences: Vec<Along>,
    /// Boards of brands, one after another. The value is how high above the ground they begin. Those from 0 on are on the
    /// wall's face, and others stand behind it.
    pub(super) boards: Vec<Along>,
    /// The stands here are a pit building. The value is the number of its floors.
    pub(super) pits: Vec<Along>,
    /// Posts of marshals, behind the walls.
    pub(super) marshals: Vec<Spot>,
    /// Masts with lights, behind the walls.
    pub(super) masts: Vec<Spot>,
    /// Over the road, each with a board on both sides.
    pub(super) bridges: Vec<f64>,
}

impl Scene {
    /// `whole` is the track's length.
    pub(super) fn barrier(&self, distance: f64, side: usize, whole: f64) -> Barrier {
        match value_at(&self.barriers, distance, side, whole) {
            Some(1.0) => Barrier::Rail,
            Some(_) => Barrier::Tyres,
            None => Barrier::Concrete,
        }
    }
}

/// Of the last one there, so that a short stretch can come after a long one around it.
pub(super) fn value_at(all: &[Along], distance: f64, side: usize, whole: f64) -> Option<f64> {
    all.iter().rev().find(|along| along.side == side && along.range.holds(distance, whole)).map(|along| along.value)
}

/// The file for a track of this length in m. Any section may be missing. The comments in
/// `content/tracks/falkenbruch.scene` explain them.
pub fn read_scene(text: &str, length: f64) -> Result<Scene, TextError> {
    let (barriers, fences, boards, pits, marshals, masts, bridges) = tb_text::read(text, |file| {
        (
            rows(file, "barriers", ["from", "to", "side", "kind"]),
            rows(file, "fences", ["from", "to", "side", "height"]),
            rows(file, "boards", ["from", "to", "side", "up"]),
            rows(file, "pits", ["from", "to", "side", "floors"]),
            rows(file, "marshals", ["at", "side"]),
            rows(file, "masts", ["at", "side"]),
            rows(file, "bridges", ["at"]),
        )
    })?;
    let mut over = Vec::new();
    for row in &few(bridges)? {
        check(row.line, row.values[0], 1.0, length)?;
        over.push(row.values[0]);
    }
    let line = boards.first().map_or(0, |row| row.line);
    let boards = stretches(&few(boards)?, length, "how high a board begins in m", 0.0, 6.0)?;
    if boards.iter().map(|along| along.range.reach).sum::<f64>() > MOST_BOARDS * length {
        return wrong(line, format!("all boards together may be {MOST_BOARDS} laps long at most"));
    }
    Ok(Scene {
        barriers: stretches(&whole(few(barriers)?, "a barrier's kind")?, length, "a barrier's kind", 1.0, 2.0)?,
        fences: stretches(&few(fences)?, length, "a fence's height in m", 1.0, 6.0)?,
        boards,
        pits: stretches(&whole(few(pits)?, "the number of floors")?, length, "the number of floors", 1.0, 3.0)?,
        marshals: spots(&few(marshals)?, length)?,
        masts: spots(&few(masts)?, length)?,
        bridges: over,
    })
}

/// So that a file doesn't take forever: a section has so many rows at most, and boards go so many times round the lap.
const MOST_ROWS: usize = 200;
const MOST_BOARDS: f64 = 3.0;

fn few<const N: usize>(rows: Vec<Row<N>>) -> Result<Vec<Row<N>>, TextError> {
    match rows.get(MOST_ROWS) {
        Some(row) => wrong(row.line, format!("a section has {MOST_ROWS} rows at most")),
        None => Ok(rows),
    }
}

/// The last value of each has to be a whole number.
fn whole(rows: Vec<Row<4>>, what: &str) -> Result<Vec<Row<4>>, TextError> {
    for row in &rows {
        if row.values[3].floor() != row.values[3] {
            return wrong(row.line, format!("{what} has to be a whole number, found {}", row.values[3]));
        }
    }
    Ok(rows)
}

/// It may go over the start line.
fn reach_of(row: &Row<4>, length: f64) -> f64 {
    let [from, to, _, _] = row.values;
    if to < from { to - from + length } else { to - from }
}

fn rows<const N: usize>(file: &mut Reader<'_>, section: &str, columns: [&str; N]) -> Vec<Row<N>> {
    if file.has_section(section) { file.rows(section, columns) } else { Vec::new() }
}

fn stretches(rows: &[Row<4>], length: f64, what: &str, low: f64, high: f64) -> Result<Vec<Along>, TextError> {
    let mut all = Vec::new();
    for row in rows {
        let [from, to, side, value] = row.values;
        check(row.line, from, side, length)?;
        check(row.line, to, side, length)?;
        if !math::is_within(value, low, high) {
            return wrong(row.line, format!("{what} has to be from {low} to {high}, found {value}"));
        }
        all.push(Along { range: Range { from, reach: reach_of(row, length) }, side: side_of(side), value });
    }
    Ok(all)
}

fn spots(rows: &[Row<2>], length: f64) -> Result<Vec<Spot>, TextError> {
    let mut all = Vec::new();
    for row in rows {
        let [at, side] = row.values;
        check(row.line, at, side, length)?;
        all.push(Spot { at, side: side_of(side) });
    }
    Ok(all)
}

fn check(line: usize, distance: f64, side: f64, length: f64) -> Result<(), TextError> {
    if !math::is_within(distance, 0.0, length) {
        return wrong(line, format!("a distance has to be from 0 to {length:.0}, found {distance}"));
    }
    if side.abs() != 1.0 {
        return wrong(line, format!("a side is 1 for left or -1 for right, found {side}"));
    }
    Ok(())
}

fn wrong<T>(line: usize, message: String) -> Result<T, TextError> {
    Err(TextError { line, message })
}
