//! How far the race is, its lights, its best lap and its results.

use super::story::{Part, State, Story};
use super::tower::{self, gap_text, paint};
use super::{Gap, GAP, LABEL, LIGHT, MARGIN, PAD, TEXT, VIOLET};
use canvas::{cleaned, clock, Align, Canvas, Grid, CORNER, GREEN, INK, PANEL, QUIET, TRACK};

/// How many lamps there are.
pub const LAMPS: u32 = 5;
const RED: canvas::Colour = [1.0, 0.07, 0.04, 1.0];

const NEWS: f64 = 440.0;
const NEWS_HEIGHT: f64 = 64.0;
const RESULTS: f64 = 860.0;
const ROW: f64 = 38.0;
const TITLE: f64 = 72.0;
const MOST: usize = 12;

/// Above the order.
pub(super) fn draw_header(canvas: &mut Canvas<'_>, story: &Story, scale: f64) {
    let grid = Grid { x: scale * MARGIN, y: scale * MARGIN, scale };
    let (width, middle) = (tower::WIDTH, grid.y + scale * 0.5 * tower::HEADER);
    canvas.panel(grid.area(0.0, 0.0, width, tower::HEADER), scale * CORNER, PANEL);
    let text = match &story.part {
        Part::Practice(next) => cleaned(next).unwrap_or_else(|| String::from("PRACTICE")),
        Part::Lights(_) => String::from("START"),
        Part::Race { is_won: true, .. } => String::from("FINISH"),
        Part::Race { lap, laps, .. } if lap >= laps && *laps > 1 => String::from("LAST LAP"),
        Part::Race { lap, laps, .. } => format!("LAP {}/{}", lap.min(&999), laps.min(&999)),
        Part::Results => String::from("RESULTS"),
    };
    let capital = canvas.fitting(&text, scale * 24.0, scale * (width - 2.0 * PAD));
    canvas.text_across(grid.across(PAD), middle, Align::Left, capital, &text, INK);
    let room = scale * (width - 3.0 * PAD) - canvas.measure(&text, capital);
    let title = cleaned(&story.title).unwrap_or_default();
    // A name that would get too small to be read says nothing.
    let capital = canvas.fitting(&title, scale * LABEL, room);
    if capital >= 0.7 * scale * LABEL {
        canvas.text_across(grid.across(width - PAD), middle, Align::Right, capital, &title, QUIET);
    }
}

/// In the middle: the lamps, and a new best lap.
pub(super) fn draw_news(canvas: &mut Canvas<'_>, story: &Story, best: Option<(usize, u64)>, ceiling: f64, scale: f64) {
    let mut grid = Grid { x: 0.5 * (canvas.window().w - scale * NEWS), y: ceiling, scale };
    let lit = match story.part {
        Part::Lights(red) => Some(red),
        Part::Race { is_start: true, .. } => Some(0),
        _ => None,
    };
    if let Some(red) = lit {
        canvas.panel(grid.area(0.0, 0.0, NEWS, NEWS_HEIGHT), scale * CORNER, PANEL);
        for i in 0..LAMPS {
            let x = grid.x + scale * NEWS * (i as f64 + 0.5) / LAMPS as f64;
            // All of them out is the start.
            let colour = if i < red { RED } else if red == 0 { GREEN } else { TRACK };
            canvas.disc(x, grid.y + scale * 0.5 * NEWS_HEIGHT, scale * 21.0, colour);
        }
        grid.y += scale * (NEWS_HEIGHT + GAP);
    }
    let Some((number, ticks)) = best else { return };
    let Some(line) = story.line(number) else { return };
    canvas.panel(grid.area(0.0, 0.0, NEWS, NEWS_HEIGHT), scale * CORNER, PANEL);
    canvas.fill(grid.area(PAD, 14.0, 6.0, NEWS_HEIGHT - 28.0), VIOLET);
    canvas.text_across(grid.across(PAD + 16.0), grid.y + scale * 20.0, Align::Left, scale * LABEL, "BEST LAP", QUIET);
    let time = clock(ticks);
    canvas.text_across(grid.across(NEWS - PAD), grid.y + scale * 0.5 * NEWS_HEIGHT, Align::Right, scale * 22.0, &time, INK);
    let name = cleaned(&line.name).unwrap_or_default();
    let room = scale * (NEWS - 3.0 * PAD - 16.0) - canvas.measure(&time, scale * 22.0);
    let capital = canvas.fitting(&name, scale * TEXT, room);
    canvas.text_across(grid.across(PAD + 16.0), grid.y + scale * 44.0, Align::Left, capital, &name, INK);
}

/// All cars in the middle of the picture, with their times.
pub(super) fn draw_results(canvas: &mut Canvas<'_>, story: &Story, scale: f64) {
    let lines = &story.lines[..story.lines.len().min(MOST)];
    let height = TITLE + ROW * lines.len() as f64 + PAD;
    let window = canvas.window();
    let grid = Grid { x: 0.5 * (window.w - scale * RESULTS), y: 0.5 * (window.h - scale * height), scale };
    canvas.panel(grid.area(0.0, 0.0, RESULTS, height), scale * CORNER, PANEL);
    let head = grid.y + scale * 0.5 * TITLE;
    let (times, bests) = (RESULTS - 210.0, RESULTS - PAD);
    canvas.text_across(grid.across(PAD), head, Align::Left, scale * 26.0, "RESULTS", INK);
    canvas.text_across(grid.across(times), head, Align::Right, scale * LABEL, "TIME", QUIET);
    canvas.text_across(grid.across(bests), head, Align::Right, scale * LABEL, "BEST LAP", QUIET);
    let best = story.best();
    for (i, line) in lines.iter().enumerate() {
        let top = TITLE + ROW * i as f64;
        let middle = grid.y + scale * (top + 0.5 * ROW);
        if i % 2 == 0 {
            canvas.fill(grid.area(0.0, top, RESULTS, ROW), canvas::faded(LIGHT, 0.4));
        }
        let place = format!("{}", i + 1);
        canvas.text_across(grid.across(48.0), middle, Align::Right, scale * TEXT, &place, INK);
        paint(canvas, &grid, 62.0, top + 9.0, line.colour, 1.0);
        let name = cleaned(&line.name).unwrap_or_default();
        let capital = canvas.fitting(&name, scale * TEXT, scale * (times - 160.0 - 84.0));
        canvas.text_across(grid.across(84.0), middle, Align::Left, capital, &name, INK);
        let (time, colour) = match (line.state, line.to_leader) {
            (State::Finished { ticks, .. }, _) if i == 0 => (clock(ticks), INK),
            (State::Finished { laps_down, .. }, _) if laps_down > 0 => (gap_text(Gap::Laps(laps_down)), INK),
            (State::Finished { .. }, Some(gap)) => (gap_text(gap), INK),
            _ => (String::from("OUT"), QUIET),
        };
        canvas.text_across(grid.across(times), middle, Align::Right, scale * TEXT, &time, colour);
        let colour = if best.is_some_and(|(number, _)| number == line.number) { VIOLET } else { QUIET };
        let lap = line.best.map_or(String::from("-"), clock);
        if colour == VIOLET {
            // Violet letters are too dark to be read.
            let width = canvas.measure(&lap, scale * TEXT) / scale;
            canvas.panel(grid.area(bests - width - 8.0, top + 5.0, width + 16.0, ROW - 10.0), scale * 5.0, VIOLET);
            canvas.text_across(grid.across(bests), middle, Align::Right, scale * TEXT, &lap, INK);
        } else {
            canvas.text_across(grid.across(bests), middle, Align::Right, scale * TEXT, &lap, colour);
        }
    }
}
