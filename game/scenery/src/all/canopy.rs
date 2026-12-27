//! How much of the sky the ground sees between trees and stands, over the map. Shadow maps take the sun away there, and
//! this takes the sky's light.

use super::trees::{self, Tree};
use math::{Vec3, blend, clamp, smooth_step};
use track::parts::{Parts, SIGNS};

/// Between two places of the map, in m.
pub(super) const CELL: f64 = 3.0;
/// No place is darker, since light also comes from the side.
const LEAST: f64 = 0.25;
/// What is above a place takes this share of the sky, and what is beside it less. Further away than `WIDE` in m, it takes
/// nothing.
const ABOVE: f64 = 0.40;
const BESIDE: f64 = 0.025;
const WIDE: f64 = 18.0;

pub(super) struct Canopy {
    x: f64,
    y: f64,
    columns: usize,
    rows: usize,
    open: Vec<f32>,
}

impl Canopy {
    pub fn new(track: &Parts, trees: &[Tree]) -> Canopy {
        let land = &track.lay.land;
        let (end_x, end_y) = land.end();
        let (columns, rows) = (((end_x - land.x) / CELL) as usize + 2, ((end_y - land.y) / CELL) as usize + 2);
        let mut canopy = Canopy { x: land.x, y: land.y, columns, rows, open: vec![1.0; columns * rows] };
        for tree in trees {
            canopy.cover(tree.foot, trees::reach(tree));
        }
        let line = &track.lay.line;
        for stand in track.stands {
            let (along, deep) = ((stand.range.reach / 4.0) as usize + 1, (stand.depth / 4.0) as usize + 1);
            for i in 0..along {
                let at = line.frame_at(stand.range.from + 4.0 * i as f64);
                for j in 0..deep {
                    let (x, y) = at.point(SIGNS[stand.side] * (stand.offset + 4.0 * j as f64) * at.level);
                    canopy.cover(math::vec3(x, y, 0.0), 3.5);
                }
            }
        }
        canopy
    }

    /// Something high up reaches so many m to each side.
    fn cover(&mut self, middle: Vec3, reach: f64) {
        let (column, row) = ((middle.x - self.x) / CELL, (middle.y - self.y) / CELL);
        let far = WIDE / CELL;
        let to = |end: f64, count: usize| clamp(end + 1.0, 0.0, count as f64) as usize;
        for j in to(row - far - 1.0, self.rows)..to(row + far, self.rows) {
            for i in to(column - far - 1.0, self.columns)..to(column + far, self.columns) {
                let away = CELL * ((i as f64 - column) * (i as f64 - column) + (j as f64 - row) * (j as f64 - row)).sqrt();
                let taken = ABOVE * (1.0 - smooth_step(0.4 * reach, 1.5 * reach, away)) + BESIDE * (1.0 - smooth_step(0.0, WIDE, away));
                self.open[j * self.columns + i] *= (1.0 - taken) as f32;
            }
        }
    }

    /// From `LEAST` to 1, where the sky is free.
    pub fn open_at(&self, x: f64, y: f64) -> f64 {
        let (column, row) = ((x - self.x) / CELL, (y - self.y) / CELL);
        if !(column >= 0.0 && row >= 0.0 && column < (self.columns - 1) as f64 && row < (self.rows - 1) as f64) {
            return 1.0;
        }
        let (i, j) = (column as usize, row as usize);
        let at = |i: usize, j: usize| self.open[j * self.columns + i] as f64;
        let (across, along) = (column - i as f64, row - j as f64);
        let near = blend(at(i, j), at(i + 1, j), across);
        let open = blend(near, blend(at(i, j + 1), at(i + 1, j + 1), across), along);
        LEAST + (1.0 - LEAST) * open
    }

    /// How much of a forest's floor there is instead of grass, from 0 to 1.
    pub fn floor_at(&self, x: f64, y: f64) -> f64 {
        1.0 - smooth_step(0.35, 0.80, self.open_at(x, y))
    }
}
