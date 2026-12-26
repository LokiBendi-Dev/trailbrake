//! What only the one at the keys has to know while others watch: small, at the bottom in the middle.

use super::gauges::{CORNER, MARGIN, PAD, QUIET};
use canvas::{cleaned, faded, wrapped, Align, Area, Canvas, INK, PANEL};

/// Height of a capital, and from one line to the next.
const TEXT: f64 = 12.0;
const LINE: f64 = 21.0;
/// Of each text.
const LINES: usize = 2;

/// The first line stands out. Gives how much of the window it takes from the bottom, in pixels.
pub(super) fn draw(canvas: &mut Canvas<'_>, texts: &[String], scale: f64) -> f64 {
    if !(scale > 0.0) || texts.is_empty() {
        return 0.0;
    }
    let window = canvas.window();
    let width = window.w / scale;
    let room = width - 2.0 * MARGIN;
    let capital = scale * TEXT;
    let mut lines = Vec::new();
    for (i, text) in texts.iter().enumerate() {
        let Some(text) = cleaned(text) else { continue };
        let colour = if i == 0 { INK } else { QUIET };
        lines.extend(wrapped(canvas, &text, capital, scale * (room - 2.0 * PAD), LINES).into_iter().map(|line| (line, colour)));
    }
    let widest = lines.iter().fold(0.0, |widest: f64, (line, _)| widest.max(canvas.measure(line, capital)));
    let (w, h) = (widest + 2.0 * scale * PAD, scale * (LINE * lines.len() as f64 + 12.0));
    let place = Area { x: 0.5 * (window.w - w), y: window.h - scale * MARGIN - h, w, h };
    canvas.panel(place, scale * CORNER, faded(PANEL, 0.8));
    for (i, (line, colour)) in lines.iter().enumerate() {
        let middle = place.y + scale * (6.0 + LINE * (i as f64 + 0.5));
        canvas.text_across(0.5 * window.w, middle, Align::Centre, capital, line, *colour);
    }
    window.h - place.y
}
