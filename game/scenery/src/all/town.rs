//! Rows of houses along a street. Each one is a box with a roof, and the windows and doors lie on its walls.

use super::Piece;
use super::build::{Builder, chance};
use super::country;
use super::plots::{self, Plot};
use super::scene::{Houses, Scene};
use super::sea;
use super::trees;
use math::{UP, Vec3, blend};
use tb_types::{Finish, Material};
use track::parts::{Parts, SIGNS};

/// How a row's houses are built.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Style {
    /// Narrow, with plaster in many colours and gables of all kinds.
    Town,
    /// Old warehouses of brick, with a gable to the street, rows of small windows and doors for goods above each other.
    Warehouse,
    /// Low halls of steel and brick.
    Hall,
}

impl Style {
    /// By its number in the file, from 1.
    pub const ALL: [Style; 3] = [Style::Town, Style::Warehouse, Style::Hall];

    /// The least and the most width in m.
    fn widths(self) -> (f64, f64) {
        match self {
            Style::Town => (6.8, 11.5),
            Style::Warehouse => (12.0, 17.0),
            Style::Hall => (22.0, 34.0),
        }
    }

    /// From one floor to the next.
    fn storey(self) -> f64 {
        match self {
            Style::Town => 3.0,
            Style::Warehouse => 2.9,
            Style::Hall => 4.6,
        }
    }
}

const PLASTERS: [[f64; 3]; 9] = [
    [0.68, 0.63, 0.52],
    [0.70, 0.52, 0.27],
    [0.56, 0.25, 0.16],
    [0.38, 0.47, 0.45],
    [0.73, 0.70, 0.64],
    [0.62, 0.43, 0.32],
    [0.33, 0.41, 0.52],
    [0.60, 0.57, 0.38],
    [0.48, 0.19, 0.13],
];
const BRICKS: [[f64; 3]; 4] = [[0.270, 0.098, 0.062], [0.215, 0.078, 0.052], [0.330, 0.140, 0.085], [0.180, 0.085, 0.065]];
const SHEETS: [[f64; 3]; 4] = [[0.30, 0.34, 0.37], [0.13, 0.23, 0.31], [0.42, 0.41, 0.38], [0.23, 0.10, 0.08]];
const TILES: [[f64; 3]; 4] = [[0.255, 0.085, 0.046], [0.200, 0.072, 0.044], [0.290, 0.120, 0.068], [0.070, 0.072, 0.080]];
const PANE: Finish = Finish::new(Material::Glass, [0.028, 0.036, 0.044]);
const FRAME: Finish = Finish::new(Material::Plain, [0.74, 0.73, 0.69]);
const TRIM: Finish = Finish::new(Material::Concrete, [0.50, 0.47, 0.41]);
const PLINTH: Finish = Finish::new(Material::Concrete, [0.23, 0.22, 0.205]);
const WOOD: Finish = Finish::new(Material::Plain, [0.095, 0.060, 0.040]);
const DOORS: [[f64; 3]; 4] = [[0.045, 0.110, 0.075], [0.125, 0.040, 0.030], [0.030, 0.065, 0.125], [0.110, 0.066, 0.036]];
const AWNINGS: [[f64; 3]; 4] = [[0.52, 0.055, 0.045], [0.055, 0.22, 0.13], [0.62, 0.54, 0.38], [0.06, 0.13, 0.30]];

/// One building, seen from the street: across to the right, up, and out of its front.
struct House {
    /// The middle of the front's foot.
    foot: Vec3,
    right: Vec3,
    out: Vec3,
    /// Half of its width.
    half: f64,
    depth: f64,
    /// Up to the eaves.
    high: f64,
    /// From the eaves to the ridge.
    roof: f64,
    /// How far its walls go down below the foot, since the ground isn't level.
    down: f64,
}

impl House {
    /// `back` is how far behind the front.
    fn at(&self, across: f64, up: f64, back: f64) -> Vec3 {
        self.foot + self.right * across + UP * up - self.out * back
    }
}

/// So many houses are in one mesh.
const TOGETHER: usize = 5;
/// The least room between a house and a wall of the track, and between a house and the sea, in m.
const WALL_GAP: f64 = 3.0;
const SEA_GAP: f64 = 4.0;

/// Neighbours in a bend may go so far into each other, in m, where nobody sees it.
const TOUCH: f64 = 0.4;

/// A house with its place, before it is built.
pub(super) struct Lot {
    /// Of its row, from 0.
    pub row: usize,
    /// In its row, for its dice.
    index: i64,
    house: House,
    floors: usize,
    is_gabled: bool,
    pub plot: Plot,
}

fn dice(index: i64, row: usize, use_of: u64) -> f64 {
    chance(index, row as i64, 500 + use_of)
}

pub(super) fn houses(track: &Parts, scene: &Scene, pieces: &mut Vec<Piece>) {
    let lots = lots(track, scene);
    for (number, row) in scene.houses.iter().enumerate() {
        let mine: Vec<&Lot> = lots.iter().filter(|lot| lot.row == number).collect();
        for some in mine.chunks(TOGETHER) {
            // The walls throw shadows. What lies on them doesn't have to.
            let (mut walls, mut details) = (Builder::new(), Builder::new());
            for lot in some {
                build(&lot.house, row.style, lot.floors, lot.is_gabled, &|use_of: u64| dice(lot.index, number, use_of), &mut walls, &mut details);
            }
            walls.finish(pieces);
            details.finish_flat(pieces);
        }
    }
}

/// All houses that have room. Of two that would cut into each other, the one that comes first in the file stays, and the
/// other one gets less deep or is left out.
pub(super) fn lots(track: &Parts, scene: &Scene) -> Vec<Lot> {
    let before = plots::landmarks(track, scene);
    let mut lots = Vec::new();
    for (number, row) in scene.houses.iter().enumerate() {
        street(track, scene, row, number, &before, &mut lots);
    }
    lots
}

fn street(track: &Parts, scene: &Scene, row: &Houses, number: usize, before: &[Plot], lots: &mut Vec<Lot>) {
    let line = &track.lay.line;
    let sign = SIGNS[row.side];
    let (narrow, wide) = row.style.widths();
    let mut past = 0.0;
    let mut index = 0;
    while past < row.range.reach {
        index += 1;
        let dice = |use_of: u64| dice(index, number, use_of);
        let width = blend(narrow, wide, dice(0));
        let start = line.wrapped(row.range.from + past);
        // In a bend, the houses' side is shorter or longer than the road.
        let offset = |distance: f64| country::wall(track, distance, row.side).map(|face| face + row.offset);
        let Some(near) = offset(start) else {
            past += width;
            continue;
        };
        let stretch = (1.0 - sign * near * line.frame_at(line.wrapped(start + 0.5 * width)).curvature).max(0.25);
        let reach = width / stretch;
        past += reach;
        if past > row.range.reach + 0.3 * reach {
            break;
        }
        let end = line.wrapped(start + reach);
        let middle = line.wrapped(start + 0.5 * reach);
        // As far back as the wall is anywhere before it.
        let (Some(half_way), Some(far)) = (offset(middle), offset(end)) else { continue };
        let front = near.max(half_way).max(far);
        let corner = |distance: f64| {
            let at = line.frame_at(distance);
            let (x, y) = at.point(sign * front * at.level);
            country::ground(track, x, y)
        };
        let (a, b) = (corner(start), corner(end));
        // From the street, the way of the road goes to the right for houses on the left.
        let (left, right) = if row.side == 0 { (a, b) } else { (b, a) };
        let way = right - left;
        let across = math::vec3(way.x, way.y, 0.0).normalized_or(math::FORWARD);
        let out = across.cross(UP);
        let half = 0.5 * way.length();
        let foot = (a + b) * 0.5;
        let plot = |depth: f64| Plot { middle: foot - out * (0.5 * depth), sides: [across * half, out * (0.5 * depth)] };
        let is_free = |plot: &Plot| before.iter().chain(lots.iter().map(|lot: &Lot| &lot.plot)).all(|other| plot.overlap(other) < TOUCH);
        let whole = row.depth * (0.9 + 0.2 * dice(1));
        let Some(depth) = [1.0, 0.75, 0.55].into_iter().map(|share| share * whole).find(|&depth| is_free(&plot(depth))) else { continue };
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut has_room = half > 2.5;
        for back in [0.0, 0.5, 1.0] {
            for aside in [-1.0, 0.0, 1.0] {
                let place = foot + across * (aside * half) - out * (back * depth);
                let ground = country::ground(track, place.x, place.y).z;
                low = low.min(ground);
                high = if back == 0.0 { high.max(ground) } else { high };
                has_room &= trees::has_room_for_house(track, place.x, place.y, WALL_GAP) && sea::inland(&scene.shores, place.x, place.y) > SEA_GAP;
            }
        }
        if !has_room {
            continue;
        }
        let floors = (row.floors as f64 + if row.style == Style::Hall { 0.0 } else { (dice(2) * 3.0).floor() - 1.0 }).max(1.0);
        let steep = match row.style {
            Style::Town => blend(1.0, 1.45, dice(3)),
            Style::Warehouse => blend(0.8, 1.1, dice(3)),
            Style::Hall => 0.32,
        };
        let is_gabled = match row.style {
            Style::Town => dice(4) < 0.62,
            _ => true,
        };
        let house = House {
            foot: math::vec3(foot.x, foot.y, high),
            right: across,
            out,
            half,
            depth,
            high: 0.5 + floors * row.style.storey() + 0.35 * dice(5),
            roof: steep * if is_gabled { half } else { (0.5 * depth).min(4.5) },
            down: high - low + 0.5,
        };
        lots.push(Lot { row: number, index, house, floors: floors as usize, is_gabled, plot: plot(depth) });
    }
}

fn pick(colours: &[[f64; 3]], dice: f64) -> [f64; 3] {
    colours[((dice * colours.len() as f64) as usize).min(colours.len() - 1)]
}

fn build(house: &House, style: Style, floors: usize, is_gabled: bool, dice: &impl Fn(u64) -> f64, walls: &mut Builder, details: &mut Builder) {
    let shade = 0.85 + 0.25 * dice(10);
    let coat = match style {
        Style::Town if dice(11) < 0.8 => Finish::new(Material::Plain, pick(&PLASTERS, dice(12))),
        Style::Hall if dice(11) < 0.6 => Finish::new(Material::Steel, pick(&SHEETS, dice(12))),
        _ => Finish::new(Material::Concrete, pick(&BRICKS, dice(12))),
    }
    .times(shade);
    let tiles = match style {
        Style::Hall => Finish::new(Material::Steel, [0.20, 0.205, 0.21]),
        _ => Finish::new(Material::Plain, pick(&TILES, dice(13))),
    };
    let at = |across: f64, up: f64, back: f64| house.at(across, up, back);
    let (half, depth, high, ridge) = (house.half, house.depth, house.high, house.high + house.roof);
    // Less sky gets to the foot of a wall, between the houses.
    let wall = |builder: &mut Builder, corners: [Vec3; 4]| {
        let normal = (corners[1] - corners[0]).cross(corners[3] - corners[0]).normalized_or(UP);
        let shades = [0.55, 0.55, 0.95, 0.95];
        let mut points = [0; 4];
        for i in 0..4 {
            points[i] = builder.vertex(corners[i], normal, coat.seeing(shades[i]));
        }
        builder.quad(points[0], points[1], points[2], points[3]);
    };
    let low = -house.down;
    wall(walls, [at(-half, low, 0.0), at(half, low, 0.0), at(half, high, 0.0), at(-half, high, 0.0)]);
    wall(walls, [at(half, low, 0.0), at(half, low, depth), at(half, high, depth), at(half, high, 0.0)]);
    wall(walls, [at(half, low, depth), at(-half, low, depth), at(-half, high, depth), at(half, high, depth)]);
    wall(walls, [at(-half, low, depth), at(-half, low, 0.0), at(-half, high, 0.0), at(-half, high, depth)]);
    // The roof hangs over by `HANG`, but not into the neighbour.
    const HANG: f64 = 0.35;
    // Steps of brick or plaster hide the roof's front.
    let is_stepped = is_gabled && style != Style::Hall && dice(14) < 0.42;
    if is_gabled {
        walls.face(&[at(-half, high, 0.0), at(half, high, 0.0), at(0.0, ridge, 0.0)], coat);
        walls.face(&[at(half, high, depth), at(-half, high, depth), at(0.0, ridge, depth)], coat);
        let (near, far) = (if is_stepped { 0.0 } else { -HANG }, depth + HANG);
        walls.face(&[at(half, high, near), at(half, high, far), at(0.0, ridge, far), at(0.0, ridge, near)], tiles);
        walls.face(&[at(-half, high, far), at(-half, high, near), at(0.0, ridge, near), at(0.0, ridge, far)], tiles);
        if !is_stepped {
            for side in [-1.0, 1.0] {
                // The board along the roof's edge.
                let (foot, top) = (at(side * half, high, near - 0.01), at(0.0, ridge, near - 0.01));
                let drop = UP * -0.28;
                let corners = if side < 0.0 { [foot + drop, top + drop, top, foot] } else { [top + drop, foot + drop, foot, top] };
                details.face(&corners, if style == Style::Hall { coat.times(0.7) } else { FRAME.times(0.9) });
            }
        }
    } else {
        let middle = 0.5 * depth;
        for side in [-1.0, 1.0] {
            let corners = [at(side * half, high, middle - side * middle), at(side * half, high, middle + side * middle), at(side * half, ridge, middle)];
            walls.face(&corners, coat);
        }
        let hang = high - HANG * house.roof / middle;
        walls.face(&[at(-half, hang, -HANG), at(half, hang, -HANG), at(half, ridge, middle), at(-half, ridge, middle)], tiles);
        walls.face(&[at(half, hang, depth + HANG), at(-half, hang, depth + HANG), at(-half, ridge, middle), at(half, ridge, middle)], tiles);
        // The gutter's side, and a dormer or two.
        details.face(&[at(-half, hang - 0.18, -HANG), at(half, hang - 0.18, -HANG), at(half, hang, -HANG), at(-half, hang, -HANG)], FRAME.times(0.8));
        let dormers = if dice(15) < 0.7 { (half / 2.6) as usize } else { 0 };
        for i in 0..dormers {
            let across = (2.0 * (i as f64 + 0.5) / dormers as f64 - 1.0) * half;
            dormer(house, across, middle, coat, tiles, walls, details);
        }
    }
    if is_stepped {
        steps(house, coat, walls);
    }
    if style != Style::Hall {
        let across = half * (0.35 + 0.3 * dice(16)) * if dice(17) < 0.5 { -1.0 } else { 1.0 };
        let back = depth * (0.3 + 0.4 * dice(18));
        let up = if is_gabled { ridge - house.roof * across.abs() / half } else { ridge - house.roof * (2.0 * back / depth - 1.0).abs() };
        walls.block(at(across, up - 0.5, back), house.right * 0.35, house.out * 0.3, 2.0, Finish::new(Material::Concrete, BRICKS[1]));
    }
    front(house, style, floors, [is_gabled, is_stepped], dice, details);
    // Where a row ends or has a gap, one sees the sides.
    for floor in 0..if style == Style::Hall { 0 } else { floors } {
        let up = 1.4 + floor as f64 * style.storey();
        for side in [-1.0, 1.0] {
            for share in [0.25, 0.7] {
                let place = |x: f64, y: f64, out: f64| at(side * (half + out), up + y, share * depth + side * x);
                window(&place, 0.45, 1.3, details);
            }
        }
    }
    // Whoever looks down on the town sees the backs.
    for floor in 0..floors {
        let count = ((2.0 * half - 1.0) / 2.6).max(1.0) as usize;
        for i in 0..count {
            let across = -(2.0 * (i as f64 + 0.5) / count as f64 - 1.0) * half;
            let up = 1.4 + floor as f64 * style.storey();
            window(&|x, y, out| at(across - x, up + y, depth + out), 0.5, 1.3, details);
        }
    }
}

/// A stepped gable stands so far before the wall below it, in m, and what lies on it too.
const STEPPED: f64 = 0.05;

/// A gable that goes up in steps in front of the roof.
fn steps(house: &House, coat: Finish, walls: &mut Builder) {
    const THICK: f64 = 0.42;
    let count = (house.half / 0.85).floor().max(3.0) as usize;
    for i in 0..count {
        let share = i as f64 / count as f64;
        let (low, high) = (house.high + house.roof * share, house.high + house.roof * (i as f64 + 1.0) / count as f64 + 0.55);
        let half = house.half * (1.0 - share);
        let at = |across: f64, up: f64, back: f64| house.at(across, up, back);
        let foot = if i == 0 { low - 0.02 } else { low + 0.55 };
        let (near, far) = (-STEPPED, THICK);
        walls.face(&[at(-half, foot, near), at(half, foot, near), at(half, high, near), at(-half, high, near)], coat);
        walls.face(&[at(half, foot, far), at(-half, foot, far), at(-half, high, far), at(half, high, far)], coat);
        for side in [-1.0, 1.0] {
            let (one, two) = if side > 0.0 { (near, far) } else { (far, near) };
            walls.face(&[at(side * half, foot, one), at(side * half, foot, two), at(side * half, high, two), at(side * half, high, one)], coat);
        }
        walls.face(&[at(-half, high, near), at(half, high, near), at(half, high, far), at(-half, high, far)], TRIM);
    }
}

/// A small house on the roof, with a window to the street.
fn dormer(house: &House, across: f64, middle: f64, coat: Finish, tiles: Finish, walls: &mut Builder, details: &mut Builder) {
    let slope = house.roof / middle;
    let (half, near) = (0.75, 0.55);
    let foot = house.high + slope * near;
    let (eaves, top) = (foot + 1.35, foot + 1.95);
    if top > house.high + house.roof - 0.3 {
        return;
    }
    let at = |aside: f64, up: f64, back: f64| house.at(across + aside, up, back);
    let back = |up: f64| (up - house.high) / slope;
    walls.face(&[at(-half, foot, near), at(half, foot, near), at(half, eaves, near), at(0.0, top, near), at(-half, eaves, near)], coat);
    walls.face(&[at(half, foot, near), at(half, eaves, back(eaves)), at(half, eaves, near)], coat);
    walls.face(&[at(-half, foot, near), at(-half, eaves, near), at(-half, eaves, back(eaves))], coat);
    let edge = near - 0.15;
    walls.face(&[at(half + 0.1, eaves - 0.08, edge), at(half + 0.1, eaves - 0.08, back(eaves)), at(0.0, top, back(top)), at(0.0, top, edge)], tiles);
    walls.face(&[at(-half - 0.1, eaves - 0.08, back(eaves)), at(-half - 0.1, eaves - 0.08, edge), at(0.0, top, edge), at(0.0, top, back(top))], tiles);
    window(&|x, y, out| at(x, foot + 0.2 + y, near - out), 0.45, 1.1, details);
}

/// Two panes in a white frame. `place` takes how far to the right, up from the sill and out of the wall.
fn window(place: &impl Fn(f64, f64, f64) -> Vec3, half: f64, high: f64, details: &mut Builder) {
    let mut sheet = |left: f64, low: f64, right: f64, top: f64, out: f64, finish: Finish| {
        details.face(&[place(left, low, out), place(right, low, out), place(right, top, out), place(left, top, out)], finish);
    };
    sheet(-half, 0.0, half, high, 0.03, FRAME);
    sheet(-half + 0.07, 0.07, -0.035, high - 0.07, 0.05, PANE);
    sheet(0.035, 0.07, half - 0.07, high - 0.07, 0.05, PANE);
}

/// What lies on the side to the street.
fn front(house: &House, style: Style, floors: usize, [is_gabled, is_stepped]: [bool; 2], dice: &impl Fn(u64) -> f64, details: &mut Builder) {
    let half = house.half;
    let on = |across: f64, up: f64, out: f64| house.at(across, up, -out);
    let mut sheet = |left: f64, low: f64, right: f64, top: f64, out: f64, finish: Finish| {
        details.face(&[on(left, low, out), on(right, low, out), on(right, top, out), on(left, top, out)], finish);
    };
    sheet(-half, -house.down, half, 0.55, 0.035, PLINTH.seeing(0.6));
    let door = Finish::new(Material::Plain, pick(&DOORS, dice(20)));
    let storey = style.storey();
    if style == Style::Hall {
        // A large gate, small windows high up and a stripe.
        let gates = (half / 6.0).max(1.0) as usize;
        for i in 0..gates {
            let across = (2.0 * (i as f64 + 0.5) / gates as f64 - 1.0) * half;
            sheet(across - 2.3, 0.0, across + 2.3, 4.2, 0.05, door.times(1.6));
            for line in 1..6 {
                sheet(across - 2.3, 0.7 * line as f64, across + 2.3, 0.7 * line as f64 + 0.05, 0.07, WOOD.times(0.6));
            }
        }
        sheet(-half + 1.0, house.high - 0.9, half - 1.0, house.high - 0.2, 0.05, PANE);
        return;
    }
    let is_old = style == Style::Warehouse;
    let count = (((2.0 * half - 0.8) / if is_old { 2.3 } else { 2.05 }) as usize).max(2);
    let middle = |i: usize| (2.0 * (i as f64 + 0.5) / count as f64 - 1.0) * (half - 0.3);
    let entry = if is_old { count / 2 } else { (dice(21) * count as f64) as usize % count };
    let has_shop = !is_old && dice(22) < 0.4;
    let has_shutters = !is_old && dice(23) < 0.35;
    let shutter = Finish::new(Material::Plain, pick(&DOORS, dice(24))).times(1.5);
    // Shades of the street's far side make the ground floor darker than the others.
    if has_shop {
        sheet(-half + 0.4, 0.55, half - 0.4, 2.55, 0.045, WOOD);
    }
    for i in 0..count {
        let across = middle(i);
        if i == entry {
            sheet(across - 0.68, 0.0, across + 0.68, 2.55, 0.05, TRIM);
            sheet(across - 0.52, 0.05, across + 0.52, 2.12, 0.07, door);
            sheet(across - 0.52, 2.17, across + 0.52, 2.45, 0.07, PANE);
        } else if has_shop {
            sheet(across - 0.88, 0.7, across + 0.88, 2.4, 0.065, PANE);
        }
    }
    // A band between the ground floor and those above.
    if !is_old && dice(25) < 0.6 {
        sheet(-half, 0.45 + storey - 0.35, half, 0.45 + storey - 0.12, 0.06, TRIM);
    }
    // In a gable there is room for one floor more, and a small window under its top.
    let attic = if is_gabled { (house.roof / storey) as usize } else { 0 };
    for floor in 0..floors + attic {
        let before = if is_stepped && floor >= floors { STEPPED } else { 0.0 };
        let on = |across: f64, up: f64, out: f64| on(across, up, out + before);
        let sill = 0.5 + floor as f64 * storey + 0.85;
        let room = if floor < floors { half } else { half * (1.0 - (sill + 1.4 - house.high) / house.roof) - 0.15 };
        for i in 0..count {
            let across = middle(i);
            if across.abs() + 0.55 > room || (floor == 0 && (i == entry || has_shop)) {
                continue;
            }
            if is_old && i == entry {
                // Doors for goods, one above the other.
                details.face(&[on(across - 0.8, sill - 0.7, 0.05), on(across + 0.8, sill - 0.7, 0.05), on(across + 0.8, sill + 1.3, 0.05), on(across - 0.8, sill + 1.3, 0.05)], shutter);
                continue;
            }
            let (wide, high) = if is_old { (0.42, 1.05) } else { (0.5, 1.45) };
            window(&|x, y, out| on(across + x, sill + y, out), wide, high, details);
            details.face(&[on(across - wide - 0.1, sill - 0.12, 0.07), on(across + wide + 0.1, sill - 0.12, 0.07), on(across + wide + 0.1, sill, 0.07), on(across - wide - 0.1, sill, 0.07)], TRIM);
            if has_shutters && floor > 0 && floor < floors {
                for side in [-1.0, 1.0] {
                    let (one, two) = (across + side * (wide + 0.04), across + side * (wide + 0.42));
                    let (left, right) = (one.min(two), one.max(two));
                    details.face(&[on(left, sill, 0.05), on(right, sill, 0.05), on(right, sill + high, 0.05), on(left, sill + high, 0.05)], shutter);
                }
            }
        }
    }
    if has_shop && dice(26) < 0.7 {
        // Cloth over the shop's windows, which one sees from both sides.
        let cloth = Finish::new(Material::Plain, pick(&AWNINGS, dice(27)));
        let (left, right) = (-half + 0.5, half - 0.5);
        details.face(&[on(left, 2.45, 1.25), on(right, 2.45, 1.25), on(right, 3.05, 0.06), on(left, 3.05, 0.06)], cloth);
        details.face(&[on(left, 2.22, 1.26), on(right, 2.22, 1.26), on(right, 2.45, 1.26), on(left, 2.45, 1.26)], cloth.times(0.85));
    }
    if is_old {
        // The beam that lifts the goods.
        let top = house.high + 0.62 * house.roof;
        details.bar(on(middle(entry), top, -0.2), on(middle(entry), top, 1.3), 0.09, WOOD);
    }
}
