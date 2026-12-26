//! Who is in the picture, at the bottom left after a cut.

use super::story::Story;
use super::tower::paint;
use super::{LABEL, MARGIN, PAD};
use canvas::{cleaned, clock, Align, Canvas, Grid, CORNER, INK, PANEL, QUIET, TRACK};

pub(super) const WIDTH: f64 = 460.0;
const HEIGHT: f64 = 104.0;
const PLACE: f64 = 72.0;

/// It stands on `floor`, in pixels from the top.
pub(super) fn draw(canvas: &mut Canvas<'_>, story: &Story, floor: f64, scale: f64) {
    let Some(line) = story.line(story.followed) else { return };
    let grid = Grid { x: scale * MARGIN, y: floor - scale * HEIGHT, scale };
    canvas.panel(grid.area(0.0, 0.0, WIDTH, HEIGHT), scale * CORNER, PANEL);
    canvas.panel(grid.area(PAD, PAD, PLACE, HEIGHT - 2.0 * PAD), scale * 6.0, TRACK);
    let place = story.place(line.number).map_or(String::new(), |place| format!("{}", place.min(99)));
    let middle = grid.y + scale * 0.5 * HEIGHT;
    canvas.text_across(grid.across(PAD + 0.5 * PLACE), middle, Align::Centre, scale * 38.0, &place, INK);
    let left = PAD + PLACE + 14.0;
    paint(canvas, &grid, left, 23.0, line.colour, 1.0);
    let name = cleaned(&line.name).unwrap_or_default();
    let capital = canvas.fitting(&name, scale * 26.0, scale * (WIDTH - PAD - left - 18.0));
    canvas.text_across(grid.across(left + 18.0), grid.y + scale * 33.0, Align::Left, capital, &name, INK);
    let below = grid.y + scale * 76.0;
    let time = |ticks: Option<u64>| ticks.map_or(String::from("-"), clock);
    let mut x = grid.across(left);
    for (label, value) in [("LAST", time(line.last.map(|last| last.ticks))), ("BEST", time(line.best))] {
        canvas.text_across(x, below, Align::Left, scale * LABEL, label, QUIET);
        x += canvas.measure(label, scale * LABEL) + scale * 8.0;
        canvas.text_across(x, below, Align::Left, scale * LABEL, &value, INK);
        x += canvas.measure(&value, scale * LABEL) + scale * 20.0;
    }
}
