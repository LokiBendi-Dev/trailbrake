//! What makes the land beside a track a place of its own: rows of vines, steep banks and a chapel. All of it stands behind
//! the walls, where no car gets.

use super::Piece;
use super::build::{Builder, Coat, chance, noise};
use super::furniture::axes;
use super::scene::{Bank, Scene, Vines};
use super::trees::{self, OAK, Tree};
use math::{UP, Vec3, blend, smooth_step, vec3};
use tb_types::{Finish, Material};
use track::parts::{Parts, SIGNS};

const VINE: Finish = Finish::new(Material::Leaves, [0.085, 0.165, 0.026]);
const WOOD: Finish = Finish::new(Material::Plain, [0.105, 0.082, 0.060]);
const EARTH: Finish = Finish::new(Material::Dirt, [0.200, 0.140, 0.085]);
const GRASS: Finish = Finish::new(Material::Grass, [0.105, 0.178, 0.038]);
/// Where one branch with leaves is on the first sheet: left, top, right and bottom.
const SPRAYS: [[f64; 4]; 2] = [[0.005, 0.505, 0.245, 0.745], [0.255, 0.505, 0.495, 0.745]];
/// From one row of vines to the next, and from one plant to the next, in m.
const ROWS: f64 = 2.4;
const PLANTS: f64 = 1.25;
/// Each mesh has this much of a row.
const GROUP: usize = 400;

/// The ground, with the banks on it.
fn land(track: &Parts, scene: &Scene, x: f64, y: f64) -> Vec3 {
    let found = track.lay.line.search(x, y);
    vec3(x, y, track.lay.lie(&found.at, found.across).height + rise(track, scene, x, y))
}

pub(super) fn vines(track: &Parts, scene: &Scene, pieces: &mut Vec<Piece>) {
    for (number, field) in scene.vines.iter().enumerate() {
        rows(track, scene, field, number as i64, pieces);
    }
}

/// The rows are straight and go away from the road, as it is in the middle of the field, turned by `turn`.
fn rows(track: &Parts, scene: &Scene, field: &Vines, number: i64, pieces: &mut Vec<Piece>) {
    let line = &track.lay.line;
    let sign = SIGNS[field.side];
    let middle = line.frame_at(line.wrapped(field.range.from + 0.5 * field.range.reach));
    let (ahead, left) = axes(&middle);
    let (sine, cosine) = elementary::sin_cos(field.turn * std::f64::consts::PI / 180.0);
    let along = left * (sign * cosine) + ahead * sine;
    let across = vec3(along.y, -along.x, 0.0);
    let (x, y) = middle.point(0.0);
    let from = vec3(x, y, 0.0);
    let (wide, long) = (0.5 * field.range.reach + 40.0, field.offset + field.depth + 60.0);
    let is_in = |x: f64, y: f64| {
        let found = line.search(x, y);
        let offset = found.across * sign / found.at.level;
        let distance = found.at.segment as f64 * line.step + found.at.past;
        field.range.holds(distance, line.length) && offset > field.offset && offset < field.offset + field.depth && trees::has_room(track, x, y, 3.0)
    };
    let (mut woods, mut leaves, mut earth) = (Builder::new(), Builder::new(), Builder::new());
    let mut plants = 0;
    let count = (wide / ROWS) as i64;
    for row in -count..count + 1 {
        let side = across * (row as f64 * ROWS);
        let mut before: Option<Vec3> = None;
        for step in -((40.0 / PLANTS) as i64)..(long / PLANTS) as i64 {
            let place = from + side + along * (step as f64 * PLANTS);
            if !is_in(place.x, place.y) {
                before = None;
                continue;
            }
            let foot = land(track, scene, place.x, place.y);
            let dice = |use_of: u64| chance(row * 4096 + step, number, 300 + use_of);
            // A post at each end and at every fourth plant.
            if before.is_none() || step % 4 == 0 {
                woods.bar(foot - UP * 0.3, foot + UP * 1.95, 0.045, WOOD.times(0.8 + 0.5 * dice(0)));
            }
            if let Some(last) = before {
                plant(last, foot, across, &dice, &mut woods, &mut leaves);
                // Bare soil below the vines, and grass between two rows.
                let (a, b) = (across * 0.45, UP * 0.05);
                let coat = Coat::plain(EARTH);
                let corners = [last - a + b, last + a + b, foot + a + b, foot - a + b];
                let found = corners.map(|corner| earth.coated(corner, UP, coat));
                earth.quad(found[3], found[2], found[1], found[0]);
                earth.quad(found[0], found[1], found[2], found[3]);
                plants += 1;
            }
            before = Some(foot);
            if plants >= GROUP {
                plants = 0;
                std::mem::replace(&mut woods, Builder::new()).finish(pieces);
                std::mem::replace(&mut leaves, Builder::new()).finish_sheet(pieces);
                std::mem::replace(&mut earth, Builder::new()).finish_flat(pieces);
            }
        }
    }
    woods.finish(pieces);
    leaves.finish_sheet(pieces);
    earth.finish_flat(pieces);
}

/// The leaves between two places of a row: a dark core, so that a row stays closed from afar, and branches around it.
fn plant(from: Vec3, to: Vec3, across: Vec3, dice: &dyn Fn(u64) -> f64, woods: &mut Builder, leaves: &mut Builder) {
    let middle = (from + to) * 0.5;
    let stem = middle + (to - from) * (0.3 * (dice(1) - 0.5));
    woods.bar(stem - UP * 0.1, stem + UP * 0.8, 0.028, WOOD.times(0.55));
    let (low, high, thick) = (0.75 + 0.1 * dice(2), 1.55 + 0.2 * dice(3), 0.13);
    let shade = VINE.times(0.42);
    for side in [-1.0, 1.0] {
        let a = across * (thick * side);
        let corners = [from + a + UP * low, to + a + UP * low, to + a + UP * high, from + a + UP * high];
        if side < 0.0 { woods.face(&corners, shade.seeing(0.6)) } else { woods.face(&[corners[1], corners[0], corners[3], corners[2]], shade.seeing(0.6)) }
    }
    let (top, a) = (UP * high, across * thick);
    woods.face(&[from - a + top, to - a + top, to + a + top, from + a + top], shade);
    let run = (to - from) * 0.5;
    for (i, side) in [-1.0, 1.0, -1.0, 1.0].into_iter().enumerate() {
        let use_of = 10 + 10 * i as u64;
        let is_top = i > 1;
        let at = middle + run * (1.2 * (dice(use_of) - 0.5)) + UP * if is_top { 1.25 } else { 0.55 };
        let half = run * (1.25 + 0.3 * dice(use_of + 1));
        let out = across * (side * (0.16 + 0.14 * dice(use_of + 2)));
        let up = UP * if is_top { 0.80 + 0.25 * dice(use_of + 3) } else { 0.95 } + across * (side * if is_top { -0.12 } else { 0.10 });
        let [mut l, t, mut r, b] = SPRAYS[(dice(use_of + 4) * 2.0) as usize % 2];
        if dice(use_of + 5) < 0.5 {
            std::mem::swap(&mut l, &mut r);
        }
        let warm = dice(use_of + 6);
        let tint = VINE.times(0.8 + 0.5 * dice(use_of + 7)).mixed(Finish::new(Material::Leaves, [0.20, 0.19, 0.03]), 0.35 * warm * warm);
        let corners = [at - half + out, at + half + out, at + half + out + up, at - half + out + up];
        let normal = (across * side + UP * 0.7).normalized_or(UP);
        let places = [[l, b], [r, b], [r, t], [l, t]];
        let mut found = [0; 4];
        for k in 0..4 {
            found[k] = leaves.on_sheet(corners[k], normal, tint.seeing(if k < 2 { 0.6 } else { 1.0 }), 0, places[k]);
        }
        leaves.quad(found[0], found[1], found[2], found[3]);
    }
}

/// Between the wall's face and a bank's foot, in m.
const VERGE: f64 = 1.0;
/// How level a bank's top is, in m, and how far it takes to begin and end along the road.
const LEVEL: f64 = 5.0;
const ENDS: f64 = 28.0;

/// Its height `out` m behind the wall's face and `past` m after its beginning.
fn profile(bank: &Bank, past: f64, out: f64) -> f64 {
    let high = bank.height;
    let far = ENDS.max(1.3 * bank.wide);
    let ends = smooth_step(0.0, far, past) * (1.0 - smooth_step(bank.range.reach - far, bank.range.reach, past));
    // Quickly at the foot, and rounded at the top.
    let share = math::clamp((out - VERGE) / bank.wide, 0.0, 1.0);
    let front = share * (1.6 - 0.6 * share * share);
    let top = VERGE + bank.wide + LEVEL;
    ends * high * front * (1.0 - smooth_step(top, top + 4.0 * high, out))
}

fn reach(bank: &Bank) -> f64 {
    VERGE + bank.wide + 4.0 * bank.height + LEVEL
}

/// A wall's face there, from the centreline.
fn wall(track: &Parts, distance: f64, side: usize) -> Option<f64> {
    let line = &track.lay.line;
    let distance = line.wrapped(distance);
    let wall = track.walls.at(line.split(distance).0, distance, side, line.length)?;
    Some(wall.offset_at(wall.range.past(distance, line.length)).0)
}

/// How high the banks are there, above the ground that wheels know.
pub(super) fn rise(track: &Parts, scene: &Scene, x: f64, y: f64) -> f64 {
    if scene.banks.is_empty() {
        return 0.0;
    }
    let line = &track.lay.line;
    let found = line.search(x, y);
    let distance = found.at.segment as f64 * line.step + found.at.past;
    let mut most: f64 = 0.0;
    for bank in &scene.banks {
        let offset = found.across * SIGNS[bank.side] / found.at.level;
        if offset <= 0.0 || !bank.range.holds(distance, line.length) {
            continue;
        }
        let Some(face) = wall(track, distance, bank.side) else { continue };
        // A slope for vines is even, and a steep one has furrows.
        let steep = math::clamp(1.4 * bank.height / bank.wide - 0.6, 0.0, 1.0);
        let ragged = 1.0 + steep * (0.5 * (noise(x, y, 11.0, 77) - 0.5) + 0.35 * (noise(x, y, 3.5, 80) - 0.5));
        most = most.max(profile(bank, bank.range.past(distance, line.length), offset - face) * ragged);
    }
    most
}

pub(super) fn banks(track: &Parts, scene: &Scene, pieces: &mut Vec<Piece>) {
    const STEP: f64 = 1.5;
    const LONG: usize = 40;
    let line = &track.lay.line;
    for bank in &scene.banks {
        let steps = (bank.range.reach / STEP) as usize;
        let columns = ((reach(bank) / 0.7) as usize).min(70);
        for first in (0..steps).step_by(LONG) {
            let mut builder = Builder::new();
            let mut last: Option<Vec<u32>> = None;
            for i in first..(first + LONG).min(steps) + 1 {
                let distance = line.wrapped(bank.range.from + i as f64 * STEP);
                let Some(face) = wall(track, distance, bank.side) else { last = None; continue };
                let at = line.frame_at(distance);
                let place = |out: f64| {
                    let (x, y) = at.point(SIGNS[bank.side] * (face + out) * at.level);
                    let place = land(track, scene, x, y);
                    // Where nothing rises, it is just below the ground.
                    place - UP * (0.25 * (1.0 - smooth_step(0.0, 0.4, rise(track, scene, x, y))))
                };
                let mut row = Vec::new();
                for j in 0..columns + 1 {
                    let out = 0.5 + j as f64 * (reach(bank) - 0.5) / columns as f64;
                    let point = place(out);
                    let (x, y) = (point.x, point.y);
                    let slope = |dx: f64, dy: f64| (land(track, scene, x + dx, y + dy).z - land(track, scene, x - dx, y - dy).z) / (2.0 * 0.4);
                    let (dx, dy) = (slope(0.4, 0.0), slope(0.0, 0.4));
                    let normal = vec3(-dx, -dy, 1.0).normalized_or(UP);
                    let steep = smooth_step(0.45, 1.1, dx.hypot(dy));
                    let bare = steep * (0.35 + 0.65 * smooth_step(0.35, 0.65, noise(x, y, 6.0, 78)));
                    let finish = GRASS.times(0.85 + 0.3 * noise(x, y, 17.0, 79));
                    let coat = Coat { finish, place: [0.0; 2], over: (Material::Dirt, 0.9 * bare) };
                    row.push(builder.coated(point, normal, coat));
                }
                if let Some(last) = &last {
                    for j in 0..columns {
                        let (a, b, c, d) = (last[j], row[j], row[j + 1], last[j + 1]);
                        if bank.side == 0 { builder.quad(a, b, c, d) } else { builder.quad(d, c, b, a) }
                    }
                }
                last = Some(row);
            }
            builder.finish(pieces);
        }
    }
}

const PLASTER: Finish = Finish::new(Material::Plain, [0.72, 0.69, 0.61]);
const STONE: Finish = Finish::new(Material::Concrete, [0.36, 0.33, 0.28]);
const TILES: Finish = Finish::new(Material::Plain, [0.225, 0.085, 0.050]);
const SLATE: Finish = Finish::new(Material::Steel, [0.055, 0.062, 0.072]);
const PANE: Finish = Finish::new(Material::Glass, [0.03, 0.04, 0.05]);
const DOOR: Finish = Finish::new(Material::Plain, [0.100, 0.045, 0.022]);
const GOLD: Finish = Finish::new(Material::Metal, [0.80, 0.52, 0.16]);

/// Where it stands, with its axes: `front` is the way that its door looks.
struct Site {
    foot: Vec3,
    front: Vec3,
    left: Vec3,
}

impl Site {
    fn at(&self, front: f64, left: f64, up: f64) -> Vec3 {
        self.foot + self.front * front + self.left * left + UP * up
    }
}

fn sites(track: &Parts, scene: &Scene) -> Vec<Site> {
    let line = &track.lay.line;
    let mut sites = Vec::new();
    for chapel in &scene.chapels {
        let at = line.frame_at(line.wrapped(chapel.at));
        let (x, y) = at.point(SIGNS[chapel.side] * chapel.offset * at.level);
        let (sine, cosine) = elementary::sin_cos(chapel.turn * std::f64::consts::PI / 180.0);
        let front = vec3(cosine, sine, 0.0);
        sites.push(Site { foot: land(track, scene, x, y), front, left: vec3(-sine, cosine, 0.0) });
    }
    sites
}

/// Old oaks beside it.
pub(super) fn chapel_trees(track: &Parts, scene: &Scene) -> Vec<Tree> {
    let mut trees = Vec::new();
    for site in sites(track, scene) {
        for (i, (front, left, size)) in [(-3.0, 11.5, 1.35), (-13.0, -9.0, 1.15), (3.0, -14.0, 0.95)].into_iter().enumerate() {
            let place = site.at(front, left, 0.0);
            trees.push(Tree { kind: OAK + i % 2, foot: land(track, scene, place.x, place.y), turn: 1.7 * i as f64, size, tint: [1.0; 3] });
        }
    }
    trees
}

pub(super) fn chapels(track: &Parts, scene: &Scene, pieces: &mut Vec<Piece>) {
    for site in sites(track, scene) {
        let mut builder = Builder::new();
        chapel(&site, &mut builder);
        builder.finish(pieces);
    }
}

fn chapel(site: &Site, builder: &mut Builder) {
    let (front, left) = (site.front, site.left);
    let block = |builder: &mut Builder, at: (f64, f64, f64), long: f64, wide: f64, high: f64, finish: Finish| {
        builder.block(site.at(at.0, at.1, at.2), front * (0.5 * long), left * (0.5 * wide), high, finish);
    };
    // The nave from -11 to 0, and the tower before it. A plinth of stone goes into the slope.
    const EAVES: f64 = 4.6;
    const RIDGE: f64 = 8.2;
    block(builder, (-5.5, 0.0, -3.0), 11.3, 6.9, 3.7, STONE);
    block(builder, (-5.5, 0.0, 0.7), 11.0, 6.6, EAVES - 0.7, PLASTER);
    for end in [-11.0, 0.0] {
        let corners = [site.at(end, -3.3, EAVES), site.at(end, 3.3, EAVES), site.at(end, 0.0, RIDGE - 0.12)];
        if end == 0.0 { builder.face(&corners, PLASTER) } else { builder.face(&[corners[1], corners[0], corners[2]], PLASTER) }
    }
    // Its roof hangs over by half a metre, and is 15 cm thick.
    for side in [-1.0, 1.0] {
        let (low, wide) = (EAVES - 0.45, 3.75 * side);
        let points = [site.at(-11.5, wide, low), site.at(0.3, wide, low), site.at(0.3, 0.0, RIDGE), site.at(-11.5, 0.0, RIDGE)];
        let mut upper = points;
        if side > 0.0 {
            upper.reverse();
        }
        builder.face(&upper, TILES);
        let lower = [upper[3] - UP * 0.15, upper[2] - UP * 0.15, upper[1] - UP * 0.15, upper[0] - UP * 0.15];
        builder.face(&lower, WOOD);
        for (a, b) in [(points[0], points[1]), (points[1], points[2]), (points[3], points[0])] {
            let (a, b) = if side > 0.0 { (b, a) } else { (a, b) };
            builder.face(&[a - UP * 0.15, b - UP * 0.15, b, a], WOOD);
        }
    }
    // Windows with round heads, three on each side.
    for side in [-1.0, 1.0] {
        for i in 0..3 {
            let middle = -2.4 - 3.1 * i as f64;
            arch(builder, site, |across, up, out| site.at(middle - across * side, side * (3.3 + out), up), 1.7, 0.42, 2.1);
        }
    }
    // The tower, with a pointed roof.
    const TOWER: f64 = 10.4;
    block(builder, (1.5, 0.0, -3.0), 3.9, 3.9, 3.7, STONE);
    block(builder, (1.5, 0.0, 0.7), 3.6, 3.6, TOWER - 0.7, PLASTER);
    for (up, more) in [(6.6, 0.12), (TOWER - 0.15, 0.22)] {
        block(builder, (1.5, 0.0, up), 3.6 + 2.0 * more, 3.6 + 2.0 * more, 0.2, STONE);
    }
    let corner = |i: usize, wide: f64, up: f64| {
        let (a, b) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][i % 4];
        site.at(1.5 + a * wide, b * wide, up)
    };
    for i in 0..4 {
        // First flat, and then steep.
        let ring = [(2.25, TOWER), (1.35, TOWER + 1.3), (0.0, TOWER + 6.6)];
        for pair in ring.windows(2) {
            let ((low, a), (high, b)) = (pair[0], pair[1]);
            let points = [corner(i, low, a), corner(i + 1, low, a), corner(i + 1, high, b), corner(i, high, b)];
            if high > 0.0 { builder.face(&points, SLATE) } else { builder.face(&points[..3], SLATE) }
        }
        let (ahead, wide) = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][i];
        let sound = |across: f64, up: f64, out: f64| {
            let far = 1.8 + out;
            site.at(1.5 + ahead * far - wide * across, wide * far + ahead * across, up)
        };
        arch(builder, site, sound, 7.6, 0.45, 1.5);
    }
    // The door, a step before it, a clock's place left empty, and a cross on top.
    let door = |across: f64, up: f64, out: f64| site.at(3.3 + out, across, up);
    shape(builder, door, 0.75, 0.78, 1.75, 0.02, STONE);
    shape(builder, door, 0.75, 0.62, 1.65, 0.05, DOOR);
    block(builder, (3.9, 0.0, -1.0), 1.4, 2.4, 1.72, STONE);
    block(builder, (4.8, 0.0, -1.2), 1.0, 2.8, 1.55, STONE);
    let top = site.at(1.5, 0.0, TOWER + 6.5);
    builder.bar(top, top + UP * 1.3, 0.045, GOLD);
    builder.bar(top + UP * 0.85 - left * 0.35, top + UP * 0.85 + left * 0.35, 0.045, GOLD);
}

/// A window in a frame of stone. `place` takes how far to the side, up and out of the wall.
fn arch(builder: &mut Builder, _site: &Site, place: impl Fn(f64, f64, f64) -> Vec3, low: f64, half: f64, high: f64) {
    shape(builder, &place, low - 0.12, half + 0.14, high + 0.02, 0.03, STONE);
    shape(builder, &place, low, half, high - 0.1, 0.05, PANE);
}

/// A flat shape with a round head: `half` wide to each side, and `high` up to where the head begins.
fn shape(builder: &mut Builder, place: impl Fn(f64, f64, f64) -> Vec3, low: f64, half: f64, high: f64, out: f64, finish: Finish) {
    const PARTS: usize = 8;
    let mut corners = vec![place(-half, low, out), place(half, low, out)];
    for i in 0..PARTS + 1 {
        let (sine, cosine) = elementary::sin_cos(std::f64::consts::PI * i as f64 / PARTS as f64);
        corners.push(place(half * cosine, low + blend(high - half, high, 1.0) - half + half * sine, out));
    }
    builder.face(&corners, finish);
}
