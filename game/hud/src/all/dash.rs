//! The display in the car: small glowing signs on its glass, with the values of the display on the screen.
//!
//! At the top are ten lamps for the shift, and below them the engine's speed as a bar. The gear and the speed are in the
//! middle. On the left are the lap, or in a race the place, and on the right the tyres and the aids. All signs lie in one
//! plane, so none may be on top of another.

use super::gauges::{self, AMBER, BLUE, DARK, GREEN, INK, QUIET, RED};
use super::lamps::Lamp;
use super::revs::ShiftRow;
use super::{laps, race, race_view, Hud};
use canvas::{Align, Colour, BAR, DISC, NO_TIME};
use tb_types::{Snapshot, RPM_PER_RAD_S};

/// A letter, a bar or a disc on the glass. Lengths are in mm, x to the driver's right and y up from the glass's middle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sign {
    /// The number of one of `canvas::shapes`.
    pub shape: usize,
    /// Where the shape's origin is.
    pub x: f64,
    pub y: f64,
    /// By how much the shape is larger, across and up.
    pub width: f64,
    pub height: f64,
    /// Linear.
    pub colour: [f32; 3],
}

/// The glass that all this is made for, in mm.
pub const DASH_WIDTH: f64 = 188.0;
pub const DASH_HEIGHT: f64 = 100.0;

/// From the middle to where the signs end. 3 mm stay free at each edge.
const SIDE: f64 = 91.0;

/// Of the lamps for the shift.
const LAMPS: usize = 10;
const LAMP: f64 = 9.0;
const LAMP_STEP: f64 = 17.0;
const LAMPS_BOTTOM: f64 = 37.5;

const REVS_BOTTOM: f64 = 26.0;
const REVS_HEIGHT: f64 = 7.5;
/// Between two parts of the bar.
const NOTCH: f64 = 0.8;

/// Heights of capitals.
const GEAR: f64 = 34.0;
const SPEED: f64 = 17.0;
const VALUE: f64 = 11.0;
const AID: f64 = 9.0;
const LABEL: f64 = 6.0;

/// What is at the sides begins this far from the middle, and the speed and the gear get no wider than twice `CENTRE`.
const INNER: f64 = 24.0;
const CENTRE: f64 = 20.0;
/// The baselines of the three labels on the left, and how far below each its value is.
const ROWS: [f64; 3] = [16.0, -8.0, -32.0];
const BELOW: f64 = 14.0;

/// The middle of what is on the right.
const RIGHT: f64 = 0.5 * (INNER + SIDE);
/// Of the strip outside of each tyre's number. It is too wide and too far away to be read as a 1.
const STRIP: f64 = 5.0;
const BESIDE: f64 = 3.0;
/// The lower edges of the front tyres and the rear ones.
const TYRES: [f64; 2] = [2.0, -14.5];
/// Of each aid's lamp, whose word is above it.
const AID_WIDTH: f64 = 30.0;
const AID_BOTTOM: f64 = -46.0;
const AID_HEIGHT: f64 = 4.0;
const AID_WORD: f64 = -39.0;

/// Of a lamp or a part of a bar that is off, as a share of its colour. The rest is as dark as the glass.
const OFF: f32 = 0.05;
/// Of the bar below idle speed, and of the word of an aid that is off.
const DIM: f32 = 0.35;
/// Of the bar's part beyond the limiter, while that is off.
const BEYOND: f32 = 0.15;

struct Pen<'a> {
    hud: &'a Hud,
    signs: Vec<Sign>,
}

pub(super) fn signs(hud: &Hud, snapshot: &Snapshot) -> Vec<Sign> {
    let mut pen = Pen { hud, signs: Vec::with_capacity(128) };
    pen.lamps(snapshot);
    pen.revs(snapshot);
    pen.middle(snapshot);
    pen.left();
    pen.tyres(snapshot);
    pen.aids(snapshot);
    let mut signs = pen.signs;
    // Whoever draws them can then draw all of one shape at once.
    signs.sort_by_key(|sign| sign.shape);
    signs
}

/// `colour` over the dark glass.
fn dim(colour: Colour, share: f32) -> Colour {
    let part = |i: usize| DARK[i] + share * (colour[i] - DARK[i]);
    [part(0), part(1), part(2), 1.0]
}

impl Pen<'_> {
    /// `x` and `y` are its lower left corner.
    fn put(&mut self, shape: usize, x: f64, y: f64, width: f64, height: f64, colour: Colour) {
        let [red, green, blue, _] = colour;
        self.signs.push(Sign { shape, x, y, width, height, colour: [red, green, blue] });
    }

    /// On the baseline `y`, and smaller if it would get wider than `most`.
    fn text(&mut self, x: f64, y: f64, align: Align, capital: f64, most: f64, text: &str, colour: Colour) {
        let capital = self.hud.widths.fitting(text, capital, most);
        let (letters, width) = self.hud.widths.places(text);
        let left = match align {
            Align::Left => x,
            Align::Centre => x - 0.5 * capital * width,
            Align::Right => x - capital * width,
        };
        for (shape, at) in letters {
            self.put(shape, left + capital * at, y, capital, capital, colour);
        }
    }

    /// From both ends to the middle: green, red, and then all of them blue when it is time.
    fn lamps(&mut self, snapshot: &Snapshot) {
        let row = self.hud.revs.row(snapshot);
        for i in 0..LAMPS {
            // Of its pair, from the ends on.
            let number = i.min(LAMPS - 1 - i);
            let own = match number {
                0 | 1 => GREEN,
                2 | 3 => RED,
                _ => BLUE,
            };
            let colour = match row {
                ShiftRow::Shift => BLUE,
                ShiftRow::Pairs(count) if number < count => own,
                ShiftRow::Pairs(_) => dim(own, OFF),
            };
            let x = LAMP_STEP * (i as f64 - 0.5 * (LAMPS - 1) as f64) - 0.5 * LAMP;
            self.put(DISC, x, LAMPS_BOTTOM, LAMP, LAMP, colour);
        }
    }

    /// As on the screen, with a notch at each of its numbers.
    fn revs(&mut self, snapshot: &Snapshot) {
        let revs = &self.hud.revs;
        let at = |rpm: f64| 2.0 * SIDE * gauges::share(rpm / revs.end);
        let (idle, limit, now) = (at(revs.idle), at(revs.limit), at(RPM_PER_RAD_S * snapshot.engine_speed));
        let full = gauges::rev_colour(revs, snapshot);
        let parts = [
            (0.0, idle.min(now), dim(full, DIM)),
            (idle, now, full),
            (now, limit, dim(INK, OFF)),
            (now.max(limit), 2.0 * SIDE, dim(RED, BEYOND)),
        ];
        let (count, step) = ((revs.end / revs.step).round() as usize, revs.step);
        for i in 0..count {
            let from = at(i as f64 * step) + if i > 0 { 0.5 * NOTCH } else { 0.0 };
            let to = at((i + 1) as f64 * step) - if i + 1 < count { 0.5 * NOTCH } else { 0.0 };
            for (start, end, colour) in parts {
                let (left, right) = (from.max(start), to.min(end));
                if right > left {
                    self.put(BAR, left - SIDE, REVS_BOTTOM, right - left, REVS_HEIGHT, colour);
                }
            }
        }
    }

    /// The gear in, or during a shift the one to come, which is dim until it is in.
    fn middle(&mut self, snapshot: &Snapshot) {
        let colour = if snapshot.next_gear != snapshot.gear { QUIET } else { INK };
        self.text(0.0, -13.0, Align::Centre, GEAR, 2.0 * CENTRE, &gauges::gear_name(snapshot.next_gear), colour);
        let (speed, unit) = gauges::speed_text(snapshot, self.hud.style.is_mph);
        self.text(0.0, -36.0, Align::Centre, SPEED, 2.0 * CENTRE, &speed, INK);
        self.text(0.0, -45.0, Align::Centre, LABEL, 2.0 * CENTRE, unit, QUIET);
    }

    /// What isn't known yet is a dash.
    fn left(&mut self) {
        let hud = self.hud;
        let dash = |text: &str| (String::from(text), QUIET);
        let rows = match (&hud.race_view, &hud.laps) {
            (Some(view), _) => {
                let (place, cars) = race_view::place(view);
                [("PLACE", (place + &cars, INK)), ("LAP", race_view::lap(view)), ("AHEAD", race_view::gap(view.ahead))]
            }
            (None, Some(times)) => {
                let gap = race::gap(&hud.race, times).unwrap_or(dash("-"));
                [("LAP", laps::present(times)), ("GAP", gap), ("LAST", laps::last(times))]
            }
            (None, None) => [("LAP", dash(NO_TIME)), ("GAP", dash("-")), ("LAST", dash(NO_TIME))],
        };
        for ((label, (value, colour)), y) in rows.into_iter().zip(ROWS) {
            self.text(-SIDE, y, Align::Left, LABEL, SIDE - INNER, label, QUIET);
            self.text(-SIDE, y - BELOW, Align::Left, VALUE, SIDE - INNER, &value, colour);
        }
    }

    /// Seen from above, so the front ones are at the top.
    fn tyres(&mut self, snapshot: &Snapshot) {
        self.text(RIGHT, ROWS[0], Align::Centre, LABEL, SIDE - INNER, "TYRES", QUIET);
        for number in 0..4 {
            let (degrees, colour) = gauges::temperature(&snapshot.wheels[number], self.hud.car.axle_of(number));
            let y = TYRES[number / 2];
            let room = SIDE - RIGHT - STRIP - BESIDE - 0.5 * BESIDE;
            if number % 2 == 0 {
                self.put(BAR, INNER, y, STRIP, VALUE, colour);
                self.text(INNER + STRIP + BESIDE, y, Align::Left, VALUE, room, &degrees, INK);
            } else {
                self.put(BAR, SIDE - STRIP, y, STRIP, VALUE, colour);
                self.text(SIDE - STRIP - BESIDE, y, Align::Right, VALUE, room, &degrees, INK);
            }
        }
    }

    /// A word for each, and below it a lamp: amber while the aid acts, and dark while it waits. One that is off has none.
    fn aids(&mut self, snapshot: &Snapshot) {
        let (abs, traction_control) = self.hud.lamps.shown(snapshot);
        for (x, name, lamp) in [(INNER, "ABS", abs), (SIDE - AID_WIDTH, "TC", traction_control)] {
            let (word, below) = match lamp {
                Lamp::Off => (dim(QUIET, DIM), None),
                Lamp::Waiting => (QUIET, Some(dim(INK, 2.0 * OFF))),
                Lamp::Acting => (AMBER, Some(AMBER)),
            };
            self.text(x + 0.5 * AID_WIDTH, AID_WORD, Align::Centre, AID, AID_WIDTH, name, word);
            if let Some(colour) = below {
                self.put(BAR, x, AID_BOTTOM, AID_WIDTH, AID_HEIGHT, colour);
            }
        }
    }
}
