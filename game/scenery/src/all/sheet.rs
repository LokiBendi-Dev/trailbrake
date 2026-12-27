//! Where the pictures are on the sheet of `assets/beside/beside.py`: people in rows, and boards.

use super::build::Builder;
use math::Vec3;
use tb_types::{Finish, Material};

/// How long a row of eight seats is, how long one of eight people who stand is, and how high each picture is, in m.
pub(super) const SITS: f64 = 4.4;
pub(super) const STANDS: f64 = 5.8;
const HIGH: f64 = 341.0 / 1024.0;
/// Rows of seats, after which comes the one of people who stand.
const ROWS: usize = 5;
/// Boards are four times as long as high.
pub(super) const BOARDS: usize = 8;
/// In place of this one, the sheet has the letters for the track's name. Use `names::show` for any board.
pub(super) const NAME: usize = 6;
/// Of `sheet.images`: the last one.
const LAYER: u32 = 2;
/// The colour that leaves the sheet's as they are.
const AS_IT_IS: Finish = Finish::new(Material::Plain, [0.2, 0.2, 0.2]);
/// Between two pictures and their edges, so that they don't mix close by.
const EDGE: f64 = 1.0 / 2048.0;

/// Left, top, right and bottom.
#[derive(Clone, Copy)]
pub(super) struct Part([f64; 4]);

/// People who sit, `count` of eight from the `first` one on, in one of the rows.
pub(super) fn seats(row: usize, first: usize, count: usize) -> Part {
    people(row % ROWS, first, count)
}

pub(super) fn standing(first: usize, count: usize) -> Part {
    people(ROWS, first, count)
}

fn people(row: usize, first: usize, count: usize) -> Part {
    let top = row as f64 * 341.0 / 2048.0;
    let (from, to) = (first.min(7), (first + count).min(8));
    Part([from as f64 / 16.0 + EDGE, top + EDGE, to as f64 / 16.0 - EDGE, top + 341.0 / 2048.0])
}

pub(super) fn board(number: usize) -> Part {
    let top = (number % BOARDS) as f64 / 8.0;
    Part([0.5 + 2.0 * EDGE, top + 2.0 * EDGE, 1.0 - 2.0 * EDGE, top + 0.125 - 2.0 * EDGE])
}

/// A part of a board's picture, from its left, top, right and bottom as shares of it.
pub(super) fn in_board(number: usize, [left, top, right, bottom]: [f64; 4]) -> Part {
    let first = (number % BOARDS) as f64 / 8.0;
    Part([0.5 + 0.5 * left, first + 0.125 * top, 0.5 + 0.5 * right, first + 0.125 * bottom])
}

impl Part {
    pub fn mirrored(self) -> Part {
        let Part([left, top, right, bottom]) = self;
        Part([right, top, left, bottom])
    }
}

/// How high the picture of people is for a row of this length.
pub(super) fn height_of(length: f64) -> f64 {
    HIGH * length
}

/// The corners are the picture's lower left one, as one looks at it, and then counterclockwise. `open` is as in `Finish`.
pub(super) fn show(part: Part, corners: [Vec3; 4], open: f64, light: f64, builder: &mut Builder) {
    let Part([left, top, right, bottom]) = part;
    let normal = (corners[1] - corners[0]).cross(corners[3] - corners[0]).normalized_or(math::UP);
    let mut found = [0; 4];
    let finish = AS_IT_IS.times(light).seeing(open);
    for (i, place) in [[left, bottom], [right, bottom], [right, top], [left, top]].into_iter().enumerate() {
        found[i] = builder.on_sheet(corners[i], normal, finish, LAYER, place);
    }
    builder.quad(found[0], found[1], found[2], found[3]);
}
