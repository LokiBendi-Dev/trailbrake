//! The track from above at the top right, with each car's place in the order on it.

use super::story::{State, Story};
use super::{LABEL, MARGIN};
use canvas::{cleaned, faded, Align, Area, Canvas, Grid, Map, CORNER, DARK, INK, MAP_SIZE, PANEL, QUIET};

const PAD: f64 = 22.0;
/// The outline is drawn larger than in the driver's display.
const LARGER: f64 = 1.24;
pub(super) const WIDTH: f64 = LARGER * MAP_SIZE + 2.0 * PAD;
const DOT: f64 = 10.0;

/// Gives where it ends, in pixels from the top.
pub(super) fn draw(canvas: &mut Canvas<'_>, map: &Map, story: &Story, scale: f64) -> f64 {
    let grid = Grid { x: canvas.window().w - scale * (MARGIN + WIDTH), y: scale * MARGIN, scale };
    let height = LARGER * map.height + 2.0 * PAD;
    let panel = grid.area(0.0, 0.0, WIDTH, height);
    canvas.panel(panel, scale * CORNER, PANEL);
    let left = grid.x + 0.5 * scale * (WIDTH - LARGER * map.width);
    let top = grid.y + scale * PAD;
    let large = scale * LARGER;
    map.draw(canvas, left, top, large, QUIET, INK);

    // The first ones lie on top, and the one in the picture above all.
    let mut order: Vec<usize> = (0..story.lines.len()).rev().filter(|&i| !matches!(story.lines[i].state, State::Out)).collect();
    order.sort_by_key(|&i| story.lines[i].number == story.followed);
    for i in order {
        let line = &story.lines[i];
        let Some((x, y)) = line.place.and_then(|place| map.place(place, 6.0)) else { continue };
        let (x, y) = (left + large * x, top + large * y);
        let is_followed = line.number == story.followed;
        let [red, green, blue] = line.colour.map(|part| if part >= 0.0 { part.min(1.0) } else { 0.0 });
        canvas.disc(x, y, scale * (DOT + if is_followed { 4.0 } else { 1.5 }), if is_followed { INK } else { DARK });
        canvas.disc(x, y, scale * DOT, [red, green, blue, 1.0]);
        let is_light = 0.21 * red + 0.72 * green + 0.07 * blue > 0.2;
        let place = format!("{}", (i + 1).min(99));
        canvas.text_across(x, y, Align::Centre, scale * 10.0, &place, if is_light { DARK } else { INK });
    }
    // Two names at most, or they would cover each other.
    let mut taken: Option<Area> = None;
    for number in [Some(story.followed), story.rival].into_iter().flatten() {
        let Some(line) = story.line(number) else { continue };
        let Some((x, y)) = line.place.and_then(|place| map.place(place, 6.0)) else { continue };
        let (x, y) = (left + large * x, top + large * y);
        let name = cleaned(&line.name).unwrap_or_default();
        let capital = canvas.fitting(&name, scale * LABEL, 0.5 * panel.w);
        let (w, h) = (canvas.measure(&name, capital) + scale * 10.0, scale * 24.0);
        // To the side where there is more room.
        let beside = scale * (DOT + 8.0);
        let x = if x < panel.x + 0.5 * panel.w { x + beside } else { x - beside - w };
        let place = Area { x: x.max(panel.x).min(panel.x + panel.w - w), y: (y - 0.5 * h).max(panel.y), w, h };
        if taken.is_some_and(|other| (other.y - place.y).abs() < h && place.x < other.x + other.w && other.x < place.x + w) {
            continue;
        }
        taken = Some(place);
        canvas.panel(place, scale * 5.0, faded(DARK, 0.75));
        canvas.text_across(place.x + 0.5 * w, place.y + 0.5 * h, Align::Centre, capital, &name, INK);
    }
    panel.y + panel.h
}
