//! What viewers of a race are shown besides the picture: the order, names, gaps, times and results, as on television.
//!
//! A `Story` is all that it knows of a race, as plain data. `Captions` remembers what was just told, such as for how long a
//! name has been there, and turns a story into rectangles. Nothing here knows where a race comes from or reads a clock.
//!
//! Numbers are units of the design, which are pixels in a window of 1920 by 1080: see `canvas::Grid`. In a stream of 1280 by
//! 720, letters have two thirds of their size, so none that matters is below 14.

mod car;
mod fight;
mod map;
mod name;
mod race;
mod recent;
mod story;
#[cfg(test)]
mod tests;
mod times;
mod tower;

use canvas::{Canvas, Colour, Map, Sheet};
use math::Vec3;
use recent::Recent;
use tb_types::{Quad, Texture};

pub use fight::Trend;
pub use story::*;

/// From the window's edges, inside of what every screen shows.
const MARGIN: f64 = 48.0;
/// Between two panels.
const GAP: f64 = 10.0;
const PAD: f64 = 16.0;
/// Heights of capitals.
const TEXT: f64 = 17.0;
const LABEL: f64 = 14.0;
/// The narrowest window for all panels at full size, and its height.
const WIDTH: f64 = 1600.0;
const HEIGHT: f64 = 1080.0;

/// Linear, for the best of all. `GREEN` is the best of this driver.
const VIOLET: Colour = [0.42, 0.10, 0.95, 1.0];
/// A line on a panel that stands out.
const LIGHT: Colour = [1.0, 1.0, 1.0, 0.13];

/// Each can be switched off, for whoever has their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Graphic {
    Tower,
    Race,
    Name,
    Fight,
    Car,
    Times,
    Map,
    /// Above the cars in the picture. The caller draws them, since they belong to the world.
    Tags,
}

pub const GRAPHICS: [Graphic; 8] = [
    Graphic::Tower,
    Graphic::Race,
    Graphic::Name,
    Graphic::Fight,
    Graphic::Car,
    Graphic::Times,
    Graphic::Map,
    Graphic::Tags,
];

impl Graphic {
    pub fn name(self) -> &'static str {
        match self {
            Graphic::Tower => "Order and gaps",
            Graphic::Race => "Laps, lights and results",
            Graphic::Name => "Name after a cut",
            Graphic::Fight => "Two cars in a fight",
            Graphic::Car => "Speed and pedals",
            Graphic::Times => "Lap and sector times",
            Graphic::Map => "Map",
            Graphic::Tags => "Names above the cars",
        }
    }
}

/// What the gaps in the order are to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GapTo {
    Leader,
    Ahead,
}

/// What somebody wants to see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    are_on: [bool; GRAPHICS.len()],
    pub gap_to: GapTo,
}

impl Choice {
    pub const ALL: Choice = Choice { are_on: [true; GRAPHICS.len()], gap_to: GapTo::Leader };

    pub fn has(&self, graphic: Graphic) -> bool {
        self.are_on[graphic as usize]
    }

    pub fn set(&mut self, graphic: Graphic, is_on: bool) {
        self.are_on[graphic as usize] = is_on;
    }

    pub fn switch(&mut self, graphic: Graphic) {
        self.set(graphic, !self.has(graphic));
    }

    pub fn switch_gaps(&mut self) {
        self.gap_to = if self.gap_to == GapTo::Leader { GapTo::Ahead } else { GapTo::Leader };
    }
}

pub struct Captions {
    letters: Texture,
    sheet: Sheet,
    map: Option<Map>,
    /// With gaps that hold still long enough to be read.
    story: Option<Story>,
    recent: Recent,
}

impl Captions {
    /// `letters` is the texture of `canvas::letters()`.
    pub fn new(letters: Texture) -> Captions {
        Captions { letters, sheet: Sheet::new(), map: None, story: None, recent: Recent::new() }
    }

    /// Points of the track's centreline in the world, in the order of driving, the first on the start line.
    pub fn set_map(&mut self, outline: &[Vec3]) {
        self.map = Map::of(outline);
    }

    /// Another race, or nobody watches any more.
    pub fn forget(&mut self) {
        self.story = None;
        self.recent = Recent::new();
    }

    /// Once a frame. `seconds` have passed for whoever watches.
    pub fn look(&mut self, mut story: Story, seconds: f64) {
        self.recent.look(&mut story, seconds);
        self.story = Some(story);
    }

    /// The rectangles of one frame for a window of `size` pixels, all inside of it. In the middle, the topmost and the
    /// lowest `top` and `bottom` pixels are taken by something else.
    pub fn quads(&self, choice: &Choice, size: (u32, u32), top: f64, bottom: f64) -> Vec<Quad> {
        let (width, height) = (size.0 as f64, size.1 as f64);
        let mut canvas = Canvas::new(&self.sheet, self.letters, width, height);
        let scale = scale(size);
        let Some(story) = &self.story else { return Vec::new() };
        let has = |graphic: Graphic| choice.has(graphic);
        // Above what is at the bottom, and at least at the margin.
        let floor = (height - bottom.max(0.0) - scale * GAP).min(height - scale * MARGIN);
        let ceiling = (top.max(0.0) + scale * GAP).max(scale * MARGIN);
        if has(Graphic::Race) {
            race::draw_news(&mut canvas, story, self.recent.best(), ceiling, scale);
        }
        if story.part == Part::Results {
            if has(Graphic::Race) {
                race::draw_results(&mut canvas, story, scale);
            }
            return canvas.into_quads();
        }
        if has(Graphic::Race) {
            race::draw_header(&mut canvas, story, scale);
        }
        if has(Graphic::Tower) {
            tower::draw(&mut canvas, story, choice.gap_to, scale);
        }
        let mut below = scale * MARGIN;
        if let (true, Some(map)) = (has(Graphic::Map), &self.map) {
            below = map::draw(&mut canvas, map, story, scale) + scale * GAP;
        }
        if has(Graphic::Times) {
            times::draw(&mut canvas, story, below, scale);
        }
        if has(Graphic::Car) {
            car::draw(&mut canvas, story, floor, scale);
        }
        if has(Graphic::Name) && self.recent.has_name() {
            name::draw(&mut canvas, story, floor, scale);
        }
        if let (true, Some((gap, trend))) = (has(Graphic::Fight), self.recent.fight()) {
            fight::draw(&mut canvas, story, gap, trend, floor, scale);
        }
        canvas.into_quads()
    }

    /// How far down the panels at the left and right may reach, in pixels, for something that goes below them.
    pub fn sides(&self, size: (u32, u32)) -> f64 {
        scale(size) * (tower::BOTTOM + GAP)
    }
}

/// Pixels for each unit of the design.
fn scale(size: (u32, u32)) -> f64 {
    (size.1 as f64 / HEIGHT).min(size.0 as f64 / WIDTH)
}
