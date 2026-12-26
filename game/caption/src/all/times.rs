//! The lap and sector times of the car in the picture, below the map.

use super::map;
use super::story::{Rank, Story};
use super::{LABEL, MARGIN, PAD, VIOLET};
use canvas::{clock, difference, short, Align, Canvas, Grid, CORNER, GREEN, INK, PANEL, QUIET};

const ROW: f64 = 30.0;
const MOST: usize = 5;

/// `top` is in pixels.
pub(super) fn draw(canvas: &mut Canvas<'_>, story: &Story, top: f64, scale: f64) {
    let Some(line) = story.line(story.followed) else { return };
    let sectors = &story.sectors[..story.sectors.len().min(MOST)];
    let grid = Grid { x: canvas.window().w - scale * (MARGIN + map::WIDTH), y: top, scale };
    canvas.panel(grid.area(0.0, 0.0, map::WIDTH, 16.0 + ROW * (sectors.len() + 2) as f64), scale * CORNER, PANEL);
    let (left, right) = (grid.across(PAD), grid.across(map::WIDTH - PAD));
    let middle = |row: usize| grid.y + scale * (8.0 + ROW * (row as f64 + 0.5));
    for (i, sector) in sectors.iter().enumerate() {
        let ink = if sector.is_old { QUIET } else { INK };
        let mark = match sector.rank {
            Rank::Best => Some(VIOLET),
            Rank::Own => Some(GREEN),
            Rank::None => None,
        };
        if let Some(colour) = mark.filter(|_| !sector.is_old) {
            canvas.fill(grid.area(6.0, 8.0 + ROW * i as f64 + 5.0, 5.0, ROW - 10.0), colour);
        }
        canvas.text_across(left, middle(i), Align::Left, scale * LABEL, &format!("S{}", i + 1), QUIET);
        canvas.text_across(grid.across(150.0), middle(i), Align::Right, scale * LABEL, &short(sector.ticks), ink);
        if let Some(best) = sector.best.filter(|_| !sector.is_old) {
            let text = difference(sector.ticks, best);
            let colour = if sector.ticks < best { GREEN } else { QUIET };
            canvas.text_across(right, middle(i), Align::Right, scale * LABEL, &text, colour);
        }
    }
    let is_best = |ticks: Option<u64>| ticks.is_some() && story.best().map(|(_, best)| best) == ticks;
    for (i, (label, ticks, is_valid)) in [
        ("LAST LAP", line.last.map(|last| last.ticks), line.last.is_none_or(|last| last.is_valid)),
        ("BEST LAP", line.best, true),
    ]
    .into_iter()
    .enumerate()
    {
        let row = sectors.len() + i;
        if is_valid && is_best(ticks) {
            canvas.fill(grid.area(6.0, 8.0 + ROW * row as f64 + 5.0, 5.0, ROW - 10.0), VIOLET);
        }
        let time = ticks.map_or(String::from("-"), clock);
        canvas.text_across(left, middle(row), Align::Left, scale * LABEL, label, QUIET);
        canvas.text_across(right, middle(row), Align::Right, scale * LABEL, &time, if is_valid { INK } else { QUIET });
    }
}
