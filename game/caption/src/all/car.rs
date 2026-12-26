//! What the car in the picture does, at the bottom right.

use super::story::{Driven, Story};
use super::{LABEL, MARGIN, PAD, TEXT};
use canvas::{cleaned, clock, fixed, Align, Canvas, Colour, Grid, AMBER, CORNER, GREEN, INK, PANEL, QUIET, TRACK};
use math::clamp_finite;
use tb_types::{AxleInfo, Wheel, KMH_PER_M_S};

pub(super) const WIDTH: f64 = 420.0;
const HEIGHT: f64 = 150.0;
const RED: Colour = [1.0, 0.07, 0.04, 1.0];
/// A tyre that is too cold for its full grip.
const BLUE: Colour = [0.12, 0.42, 1.0, 1.0];

pub(super) fn draw(canvas: &mut Canvas<'_>, story: &Story, floor: f64, scale: f64) {
    let Some(Driven { latest, front, rear }) = &story.car else { return };
    let grid = Grid { x: canvas.window().w - scale * (MARGIN + WIDTH), y: floor - scale * HEIGHT, scale };
    canvas.panel(grid.area(0.0, 0.0, WIDTH, HEIGHT), scale * CORNER, PANEL);
    // The name in the picture goes after some seconds, and this one stays.
    let head = grid.y + scale * 28.0;
    let time = story.lap_time.map_or(String::new(), |ticks| {
        // Thousandths of a clock that runs are a blur.
        let text = clock(ticks);
        String::from(&text[..text.len() - 2])
    });
    canvas.text_across(grid.across(WIDTH - PAD), head, Align::Right, scale * TEXT, &time, INK);
    if let Some(line) = story.line(story.followed) {
        let name = cleaned(&line.name).unwrap_or_default();
        let place = story.place(line.number).unwrap_or(0).min(99);
        let text = format!("{place}  {name}");
        let capital = canvas.fitting(&text, scale * TEXT, scale * (WIDTH - 2.0 * PAD - 110.0));
        canvas.text_across(grid.across(PAD), head, Align::Left, capital, &text, INK);
    }
    canvas.panel(grid.area(PAD, 56.0, 74.0, 78.0), scale * 6.0, TRACK);
    let gear = match latest.next_gear {
        gear if gear < 0 => String::from("R"),
        0 => String::from("N"),
        gear => format!("{}", gear.min(99)),
    };
    canvas.text_across(grid.across(PAD + 37.0), grid.y + scale * 95.0, Align::Centre, scale * 42.0, &gear, INK);
    let speed = fixed(KMH_PER_M_S * latest.body.velocity.length(), 0, 999.0);
    canvas.text(grid.across(210.0), grid.down(110.0), Align::Right, scale * 42.0, &speed, INK);
    canvas.text(grid.across(210.0), grid.down(132.0), Align::Right, scale * LABEL, "km/h", QUIET);
    for (y, value, colour) in [(64.0, latest.control.throttle, GREEN), (92.0, latest.control.brake, RED)] {
        canvas.fill(grid.area(230.0, y, 96.0, 18.0), TRACK);
        canvas.fill(grid.area(230.0, y, 96.0 * clamp_finite(value, 0.0, 1.0), 18.0), colour);
    }
    // To the left is up to the left.
    let steering = clamp_finite(latest.control.steering, -1.0, 1.0);
    canvas.fill(grid.area(230.0, 120.0, 96.0, 10.0), TRACK);
    canvas.fill(grid.area(278.0 - 48.0 * steering.max(0.0), 120.0, 48.0 * steering.abs(), 10.0), INK);
    for (i, wheel) in latest.wheels.iter().enumerate() {
        let (x, y) = (346.0 + 32.0 * (i % 2) as f64, 60.0 + 38.0 * (i / 2) as f64);
        tyre(canvas, &grid, x, y, wheel, if i < 2 { front } else { rear });
    }
}

/// As full as it has tread, in the colour of its heat.
fn tyre(canvas: &mut Canvas<'_>, grid: &Grid, x: f64, y: f64, wheel: &Wheel, axle: &AxleInfo) {
    let colour = if wheel.tread_temperature < axle.warm_from {
        BLUE
    } else if wheel.tread_temperature > axle.warm_to {
        AMBER
    } else {
        INK
    };
    let height = 32.0 * clamp_finite(1.0 - wheel.wear, 0.0, 1.0);
    canvas.fill(grid.area(x, y, 22.0, 32.0), TRACK);
    canvas.fill(grid.area(x, y + 32.0 - height, 22.0, height), colour);
}
