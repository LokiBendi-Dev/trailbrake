//! The track's name on boards, put together from the letters that `assets/beside/beside.py` draws in place of a board.

use super::build::Builder;
use super::sheet::{self, Part};
use math::Vec3;

/// Each letter and how wide the middles of its strokes are, for one that is 1 high. In two rows, as on the sheet.
const LETTERS: [(char, f64); 30] = [
    ('A', 0.6), ('B', 0.6), ('C', 0.6), ('D', 0.6), ('E', 0.54), ('F', 0.52), ('G', 0.6), ('H', 0.6), ('I', 0.0), ('J', 0.44),
    ('K', 0.6), ('L', 0.5), ('M', 0.76), ('N', 0.6), ('O', 0.6), (' ', 0.25),
    ('P', 0.6), ('Q', 0.6), ('R', 0.6), ('S', 0.6), ('T', 0.6), ('U', 0.6), ('V', 0.6), ('W', 0.84), ('X', 0.6), ('Y', 0.6),
    ('Z', 0.6), ('Ä', 0.6), ('Ö', 0.6), ('Ü', 0.6),
];
const IN_ROW: usize = 16;
/// Of a line, and from one letter to the next, by the height between the middles of the lines.
const STROKE: f64 = 0.19;
const GAP: f64 = 0.17;
/// Pixels for that height, of the blue around all letters, and of a row.
const PIXELS: f64 = 68.0;
const MARGIN: f64 = 16.0;
const ROW: f64 = 112.0;
/// How far a letter's foot is above the lower edge of its row.
const BELOW: f64 = 0.16;
/// A letter's part of the sheet is as high as its row.
const SHOWN: f64 = ROW / PIXELS;
/// Of a board's picture on the sheet, in pixels.
const LONG: f64 = 1024.0;
const HIGH: f64 = 256.0;

/// On a board of 4 by 1 m: how long a name gets, how high its letters, the middle of them, and how much they lean.
const LONGEST: f64 = 3.7;
const HIGHEST: f64 = 0.42;
const MIDDLE: f64 = 0.535;
const SLANT: f64 = 0.18;
/// Of the white line at its foot.
const LINE: f64 = 0.08;
pub(super) const MOST_LETTERS: usize = 24;

/// Where a letter's column is on the sheet's half: its row, how far it is from the left edge, and how wide, in pixels.
#[derive(Clone, Copy)]
struct Letter {
    row: usize,
    left: f64,
    wide: f64,
}

/// Small letters count as large ones.
fn letter_of(letter: char) -> Option<Letter> {
    let large = match letter {
        'ä' => 'Ä',
        'ö' => 'Ö',
        'ü' => 'Ü',
        other => other.to_ascii_uppercase(),
    };
    let (mut row, mut left) = (0, MARGIN);
    for (i, &(known, middles)) in LETTERS.iter().enumerate() {
        if i == IN_ROW {
            (row, left) = (1, MARGIN);
        }
        let wide = (middles + STROKE + GAP) * PIXELS;
        if known == large {
            return Some(Letter { row, left, wide });
        }
        left += wide;
    }
    None
}

/// The first letter of a name that no board can show.
pub(super) fn unknown_in(name: &str) -> Option<char> {
    name.chars().find(|&letter| letter_of(letter).is_none())
}

/// A board that a name is laid on: its lower left corner, 1 m along it and 1 m up, if it were 4 by 1 m.
struct Board {
    low: Vec3,
    along: Vec3,
    up: Vec3,
    /// Where the row of letters begins and ends.
    foot: f64,
    head: f64,
    open: f64,
    light: f64,
}

impl Board {
    /// A column of it, from its foot to its head. Each edge is so far from the board's middle, and leans or doesn't.
    fn column(&self, left: (f64, f64), right: (f64, f64), letters: Part, builder: &mut Builder) {
        for (from, to, part) in [(0.0, LINE, white()), (LINE, self.foot, blue()), (self.foot, self.head, letters), (self.head, 1.0, blue())] {
            let point = |(edge, lean): (f64, f64), height: f64| {
                self.low + self.along * (2.0 + edge + lean * SLANT * (height - MIDDLE)) + self.up * height
            };
            let corners = [point(left, from), point(right, from), point(right, to), point(left, to)];
            sheet::show(part, corners, self.open, self.light, builder);
        }
    }
}

/// One of the brands, or the track's name at its number. The corners are as for `sheet::show`.
pub(super) fn show(number: usize, name: &str, corners: [Vec3; 4], open: f64, light: f64, builder: &mut Builder) {
    if number % sheet::BOARDS != sheet::NAME {
        return sheet::show(sheet::board(number), corners, open, light, builder);
    }
    let letters: Vec<Letter> = name.chars().filter_map(letter_of).collect();
    let mut long = 0.0;
    for letter in &letters {
        long += letter.wide / PIXELS;
    }
    let size = (HIGHEST / (1.0 + STROKE)).min(LONGEST / long.max(1.0));
    let foot = MIDDLE - size * (0.5 + 0.5 * STROKE + BELOW);
    let [low, right, _, top] = corners;
    let board = Board { low, along: (right - low) * 0.25, up: top - low, foot, head: foot + size * SHOWN, open, light };
    let mut at = -0.5 * size * long;
    board.column((-2.0, 0.0), (at, 1.0), blue(), builder);
    for letter in &letters {
        let next = at + size * letter.wide / PIXELS;
        let top = MARGIN + ROW * letter.row as f64;
        let picture = part(letter.left, top, letter.wide, ROW);
        board.column((at, 1.0), (next, 1.0), picture, builder);
        at = next;
    }
    board.column((at, 1.0), (2.0, 0.0), blue(), builder);
}

/// Of the letters' picture, in pixels from its upper left corner.
fn part(left: f64, top: f64, wide: f64, high: f64) -> Part {
    sheet::in_board(sheet::NAME, [left / LONG, top / HIGH, (left + wide) / LONG, (top + high) / HIGH])
}

/// The middle of the space, which is blue.
fn blue() -> Part {
    let left = letter_of(' ').map_or(0.0, |space| space.left);
    part(left + 14.0, MARGIN + 0.4 * ROW, 12.0, 0.2 * ROW)
}

/// Of what is right of the last letter and its margin.
fn white() -> Part {
    let left = letter_of('Ü').map_or(0.0, |last| last.left + last.wide);
    part(left + MARGIN + 24.0, MARGIN + 1.5 * ROW, 12.0, 0.2 * ROW)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All of them fit into their row, and the white after the last one, too.
    #[test]
    fn the_letters_fit_on_the_sheet() {
        let end = |letter: char| letter_of(letter).map(|found| found.left + found.wide).unwrap();
        assert!(end(' ') + MARGIN <= LONG && end('Ü') + MARGIN + 50.0 <= LONG && 2.0 * (MARGIN + ROW) <= HIGH);
        assert!(letter_of(' ').unwrap().row == 0 && letter_of('p').unwrap().row == 1);
        // With the dots of an Ö.
        assert!(BELOW + 1.03 + STROKE < SHOWN);
    }

    /// Long or short, or without a name, the whole board is covered once, and nothing sticks out.
    #[test]
    fn a_name_covers_its_board_once() {
        for name in ["", "I", "Rabenkamm", "FALKENBRUCHRING", "Über Öd und Äcker WWWWWW"] {
            assert!(unknown_in(name).is_none() && name.chars().count() <= MOST_LETTERS);
            let mut builder = Builder::new();
            let corners = [(0.0, 0.0), (4.0, 0.0), (4.0, 1.0), (0.0, 1.0)].map(|(x, y)| math::vec3(x, y, 0.0));
            show(sheet::NAME, name, corners, 1.0, 1.0, &mut builder);
            let mut pieces = Vec::new();
            builder.finish_sheet(&mut pieces);
            let mut area = 0.0;
            for piece in &pieces {
                for corners in piece.shape.indices.chunks(3) {
                    let [a, b, c] = [0, 1, 2].map(|i| {
                        let [x, y, z] = piece.shape.vertices[corners[i] as usize].position;
                        piece.origin + math::vec3(x as f64, y as f64, z as f64)
                    });
                    for point in [a, b, c] {
                        assert!(math::is_within(point.x, -1e-5, 4.00001) && math::is_within(point.y, -1e-5, 1.00001), "{name} {point:?}");
                    }
                    let twice = (b - a).cross(c - a).z;
                    assert!(twice > 0.0, "{name}");
                    area += 0.5 * twice;
                }
            }
            assert!((area - 4.0).abs() < 1e-4, "{name} {area}");
        }
        assert!(unknown_in("Ring 2") == Some('2'));
    }
}
