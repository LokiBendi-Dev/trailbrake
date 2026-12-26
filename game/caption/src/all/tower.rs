//! The order at the left, with a gap for each car.

use super::story::{Gap, Line, Part, State, Story};
use super::{GapTo, GAP, LIGHT, MARGIN, PAD, TEXT};
use canvas::{cleaned, clock, faded, fixed, short, Align, Canvas, Colour, Grid, AMBER, CORNER, INK, PANEL, QUIET};

pub(super) const WIDTH: f64 = 390.0;
/// Of the panel above it, which says how far the race is.
pub(super) const HEADER: f64 = 62.0;
const TOP: f64 = MARGIN + HEADER + GAP;
const ROW: f64 = 34.0;
const MOST: usize = 12;
const EDGE: f64 = 8.0;
/// Where the lowest row ends at most.
pub(super) const BOTTOM: f64 = TOP + 2.0 * EDGE + ROW * MOST as f64;
/// The place ends here, then come the paint and the name.
const PLACES: f64 = 44.0;
const PAINT: f64 = 56.0;
const NAMES: f64 = 74.0;
/// The widest that a gap gets.
const VALUES: f64 = 122.0;
/// Two that are no further apart in s are marked.
const CLOSE: f64 = 1.0;

pub(super) fn draw(canvas: &mut Canvas<'_>, story: &Story, gap_to: GapTo, scale: f64) {
    let lines = &story.lines[..story.lines.len().min(MOST)];
    if lines.is_empty() {
        return;
    }
    let grid = Grid { x: scale * MARGIN, y: scale * TOP, scale };
    canvas.panel(grid.area(0.0, 0.0, WIDTH, 2.0 * EDGE + ROW * lines.len() as f64), scale * CORNER, PANEL);
    for (i, line) in lines.iter().enumerate() {
        let top = EDGE + ROW * i as f64;
        let middle = grid.y + scale * (top + 0.5 * ROW);
        if line.number == story.followed {
            canvas.fill(grid.area(0.0, top, WIDTH, ROW), LIGHT);
        }
        let is_gone = matches!(line.state, State::Out | State::Away);
        let ink = if is_gone { QUIET } else { INK };
        canvas.text_across(grid.across(PLACES), middle, Align::Right, scale * TEXT, &format!("{}", i + 1), ink);
        paint(canvas, &grid, PAINT, top + 7.0, line.colour, if is_gone { 0.3 } else { 1.0 });
        let name = cleaned(&line.name).unwrap_or_default();
        let capital = canvas.fitting(&name, scale * TEXT, scale * (WIDTH - PAD - VALUES - 8.0 - NAMES));
        canvas.text_across(grid.across(NAMES), middle, Align::Left, capital, &name, ink);
        let (value, colour) = value(line, i == 0, &story.part, gap_to);
        let capital = canvas.fitting(&value, scale * TEXT, scale * VALUES);
        canvas.text_across(grid.across(WIDTH - PAD), middle, Align::Right, capital, &value, colour);
        // From this car to the one ahead of it.
        if i > 0 && is_close(line) && matches!(lines[i - 1].state, State::Driving | State::Off) {
            canvas.fill(grid.area(6.0, top - 0.5 * ROW + 4.0, 4.0, ROW - 8.0), AMBER);
        }
    }
}

/// A bar in the paint of a car, with a rim if that is as dark as the panel.
pub(super) fn paint(canvas: &mut Canvas<'_>, grid: &Grid, x: f64, y: f64, colour: [f32; 3], solid: f32) {
    let [red, green, blue] = colour.map(|part| if part >= 0.0 { part.min(1.0) } else { 0.0 });
    if 0.21 * red + 0.72 * green + 0.07 * blue < 0.04 {
        canvas.fill(grid.area(x - 1.5, y - 1.5, 10.0, 23.0), faded(QUIET, solid));
    }
    canvas.fill(grid.area(x, y, 7.0, 20.0), [red, green, blue, solid]);
}

fn is_close(line: &Line) -> bool {
    line.state == State::Driving && matches!(line.to_ahead, Some(Gap::Road(gap)) if gap < CLOSE)
}

fn value(line: &Line, is_first: bool, part: &Part, gap_to: GapTo) -> (String, Colour) {
    let is_race = !matches!(part, Part::Practice(_));
    match line.state {
        State::Out => return (String::from("OUT"), QUIET),
        State::Away => return (String::from("AWAY"), QUIET),
        State::Off if is_race => return (String::from("OFF"), AMBER),
        State::Finished { ticks, .. } if is_first => return (clock(ticks), INK),
        _ => {}
    }
    if is_first {
        return match line.best {
            Some(best) if !is_race => (clock(best), INK),
            None if !is_race => (String::from("-"), QUIET),
            _ => (String::from(if gap_to == GapTo::Leader { "LEADER" } else { "INTERVAL" }), QUIET),
        };
    }
    match if gap_to == GapTo::Leader { line.to_leader } else { line.to_ahead } {
        Some(gap) => (gap_text(gap), INK),
        None => (String::from("-"), QUIET),
    }
}

pub(super) fn gap_text(gap: Gap) -> String {
    match gap {
        Gap::Road(seconds) => format!("+{}", fixed(seconds.max(0.0), 1, 9999.0)),
        Gap::Time(ticks) => format!("+{}", short(ticks)),
        Gap::Laps(1) => String::from("+1 LAP"),
        Gap::Laps(laps) => format!("+{} LAPS", laps.min(99)),
    }
}
