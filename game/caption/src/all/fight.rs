//! Two cars that fight for a place, at the bottom in the middle.

use super::story::Story;
use super::tower::{gap_text, paint};
use super::{LABEL, PAD, TEXT};
use canvas::{cleaned, Align, Canvas, Grid, AMBER, CORNER, INK, PANEL, QUIET};

const WIDTH: f64 = 560.0;
const HEIGHT: f64 = 74.0;
/// For the gap in the middle.
const MIDDLE: f64 = 136.0;

/// What becomes of a gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trend {
    Closing,
    Steady,
    Opening,
}

/// `pair` are the numbers of the one ahead, who is on the left, and of the one behind.
pub(super) fn draw(canvas: &mut Canvas<'_>, story: &Story, pair: (usize, usize), trend: Trend, floor: f64, scale: f64) {
    let (Some(ahead), Some(behind)) = (story.line(pair.0), story.line(pair.1)) else { return };
    let grid = Grid { x: 0.5 * (canvas.window().w - scale * WIDTH), y: floor - scale * HEIGHT, scale };
    canvas.panel(grid.area(0.0, 0.0, WIDTH, HEIGHT), scale * CORNER, PANEL);
    let middle = grid.y + scale * 0.5 * HEIGHT;
    let centre = grid.across(0.5 * WIDTH);
    let gap = behind.to_ahead.map_or(String::from("-"), gap_text);
    let capital = canvas.fitting(&gap, scale * 24.0, scale * (MIDDLE - 8.0));
    let (word, colour) = match trend {
        Trend::Closing => ("CLOSING", AMBER),
        Trend::Steady => ("", QUIET),
        Trend::Opening => ("OPENING", QUIET),
    };
    let height = if word.is_empty() { middle } else { grid.y + scale * 28.0 };
    canvas.text_across(centre, height, Align::Centre, capital, &gap, INK);
    canvas.text_across(centre, grid.y + scale * 56.0, Align::Centre, scale * LABEL, word, colour);
    let side = 0.5 * (WIDTH - MIDDLE);
    for (left, line) in [(0.0, ahead), (0.5 * (WIDTH + MIDDLE), behind)] {
        let place = story.place(line.number).map_or(String::new(), |place| format!("{}", place.min(99)));
        canvas.text_across(grid.across(left + PAD + 24.0), middle, Align::Right, scale * TEXT, &place, QUIET);
        paint(canvas, &grid, left + PAD + 32.0, 0.5 * HEIGHT - 10.0, line.colour, 1.0);
        let name = cleaned(&line.name).unwrap_or_default();
        let capital = canvas.fitting(&name, scale * TEXT, scale * (side - PAD - 46.0 - 6.0));
        canvas.text_across(grid.across(left + PAD + 46.0), middle, Align::Left, capital, &name, INK);
    }
}
