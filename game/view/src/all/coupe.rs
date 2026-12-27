//! What a closed racing car has in place of an open one's humps and low windscreen: a roof, windows and a wing.
//!
//! It is for the bodies that are made up. Lengths are as in `body`.

use math::{blend, clamp, vec3, Vec3};
use tb_types::{CarInfo, Finish, Material};

use super::body::{DARK, GLASS, METAL, PAINT};
use super::hull::{spread, Hull, Opening};
use super::mesh::{slice, Builder, Side};

const LINING: Finish = Finish::new(Material::Plain, [0.020, 0.020, 0.023]);

/// The roof is flat between these, from the centre of mass of a car whose axles are as far from it as `MIDDLE` says.
const ROOF: (f64, f64) = (-0.62, 0.02);
const ROOF_HEIGHT: f64 = 1.21;
const ROOF_HALF: f64 = 0.50;
/// Of its corners, above which it bulges.
const CORNER: f64 = 1.165;
/// Half the width of the windows' lower edges, which lie on the skin.
const FOOT_HALF: f64 = 0.62;
/// How far ahead of the cockpit's front the windscreen begins, and how far behind its back the rear window ends.
const AHEAD: f64 = 0.10;
const BEHIND: f64 = 0.52;
/// Between the side window and the panel behind it.
const PILLAR: f64 = -0.47;
const COLUMNS: usize = 14;

/// A car whose tyres are only warm above this many degrees Celsius has slicks, and is a closed racing car. The roadster's are
/// warm from 35, the touring car's from 49 and the GT3 car's from 70.
const SLICKS: f64 = 43.0;
/// The middle between the axles, from the centre of mass, where the roof and all that is inside are made for: the GT3 car's.
const MIDDLE: f64 = 0.053;

pub(super) fn is_racing(car: &CarInfo) -> bool {
    car.front.warm_from.min(car.rear.warm_from) > SLICKS
}

/// How far ahead of the usual place a closed car's cabin is. A heavy engine over the driven front wheels moves the centre of
/// mass, and not the driver.
pub(super) fn ahead(car: &CarInfo) -> f64 {
    if is_racing(car) { 0.5 * (car.front.position + car.rear.position) - MIDDLE } else { 0.0 }
}

/// The greenhouse, whose lower edge lies on the skin.
struct House<'a> {
    hull: &'a Hull,
    back: f64,
    front: f64,
}

impl House<'_> {
    fn new<'a>(hull: &'a Hull, opening: &Opening) -> House<'a> {
        House { hull, back: opening.back - BEHIND, front: opening.front + AHEAD }
    }

    fn foot(&self, x: f64, y: f64) -> Vec3 {
        vec3(x, y, self.hull.at(x, self.hull.at_width(x, y.abs())).z - 0.005)
    }

    /// From the skin to the upper edge at the side, `share` of the way.
    fn side(&self, x: f64, share: f64) -> Vec3 {
        let foot = self.foot(x, FOOT_HALF);
        let rise = if x > ROOF.1 { (self.front - x) / (self.front - ROOF.1) } else { (x - self.back) / (ROOF.0 - self.back) };
        let up = share * clamp(rise, 0.0, 1.0);
        vec3(x, blend(FOOT_HALF, ROOF_HALF, up), blend(foot.z, CORNER, up))
    }

    /// A pane across the car, from the skin at `foot` to the roof's edge at `top`.
    fn pane(&self, foot: f64, top: f64) -> Vec<Vec<Vec3>> {
        // The middle is ahead of the corners in front, and behind them at the back.
        let bulge = if foot > top { 0.10 } else { -0.05 };
        let row = |share: f64| -> Vec<Vec3> {
            across()
                .map(|side| {
                    let low = self.foot(foot + bulge * (1.0 - side * side), FOOT_HALF * side);
                    let high = roof(top + 0.4 * bulge * (1.0 - side * side), side);
                    low.blend(high, share)
                })
                .collect()
        };
        [0.0, 0.35, 0.7, 1.0].map(row).to_vec()
    }
}

/// From one side to the other, -1 to 1.
fn across() -> impl Iterator<Item = f64> {
    (0..COLUMNS + 1).map(|i| 2.0 * i as f64 / COLUMNS as f64 - 1.0)
}

fn roof(x: f64, side: f64) -> Vec3 {
    let square = side * side;
    vec3(x, ROOF_HALF * side, blend(ROOF_HEIGHT, CORNER, square * square))
}

/// The roof with its pillars, and the cage below it.
pub(super) fn top(builder: &mut Builder, hull: &Hull, opening: &Opening) {
    let house = House::new(hull, opening);
    let inside = vec3(-0.3, 0.0, 0.9);
    let sheet = |drop: f64| -> Vec<Vec<Vec3>> {
        let mut rows = Vec::new();
        for x in spread(ROOF.0 - 0.02, ROOF.1 + 0.04, 6) {
            rows.push(across().map(|side| roof(x, side) - vec3(0.0, 0.0, drop)).collect());
        }
        rows
    };
    builder.surface(&sheet(0.0), Side::AwayFrom(inside), PAINT);
    builder.surface(&sheet(0.022), Side::Towards(inside), LINING);
    for side in [-1.0, 1.0] {
        let mirrored = |p: Vec3| vec3(p.x, side * p.y, p.z);
        let edge = |from: f64, to: f64| [mirrored(house.side(from, 1.0)), mirrored(house.side(to, 1.0))];
        // Thin and dark, since the driver looks past it.
        builder.tube(&edge(house.front, ROOF.1), 0.017, 8, DARK);
        builder.tube(&edge(ROOF.1, ROOF.0), 0.024, 8, PAINT);
        builder.tube(&edge(ROOF.0, house.back), 0.024, 8, PAINT);
        builder.tube(&[mirrored(house.side(PILLAR, 0.0)), mirrored(house.side(PILLAR, 1.0))], 0.022, 6, DARK);
        // The panel between the door and the rear window.
        let places = spread(house.back, PILLAR, 5);
        let row = |share: f64| -> Vec<Vec3> { places.iter().map(|x| mirrored(house.side(*x, share))).collect() };
        builder.surface(&[row(0.0), row(0.5), row(1.0)], Side::AwayFrom(vec3(-0.7, 0.0, 0.9)), PAINT);
        let lining = |share: f64| -> Vec<Vec3> { row(share).iter().map(|p| *p - vec3(0.0, side * 0.02, 0.0)).collect() };
        builder.surface(&[lining(0.0), lining(0.5), lining(1.0)], Side::Towards(vec3(-0.7, 0.0, 0.9)), LINING);
    }
    let hoop = [(-0.52, 0.20), (-0.52, 0.85), (-0.45, 1.13), (0.45, 1.13), (0.52, 0.85), (0.52, 0.20)];
    builder.tube(&hoop.map(|(y, z)| vec3(-0.56, y, z)), 0.02, 8, METAL);
    for side in [-1.0, 1.0] {
        builder.tube(&[vec3(-0.56, side * 0.45, 1.12), vec3(-1.0, side * 0.45, 0.84)], 0.018, 8, METAL);
    }
}

pub(super) fn windows(builder: &mut Builder, hull: &Hull, opening: &Opening) {
    let house = House::new(hull, opening);
    builder.surface(&house.pane(house.front, ROOF.1), Side::Towards(vec3(5.0, 0.0, 2.0)), GLASS);
    builder.surface(&house.pane(house.back, ROOF.0), Side::Towards(vec3(-5.0, 0.0, 3.0)), GLASS);
    for side in [-1.0, 1.0] {
        let places = spread(PILLAR, house.front, 9);
        let row = |share: f64| -> Vec<Vec3> {
            places.iter().map(|x| house.side(*x, share)).map(|p| vec3(p.x, side * p.y, p.z)).collect()
        };
        builder.surface(&[row(0.0), row(0.5), row(1.0)], Side::AwayFrom(vec3(0.0, 0.0, 0.9)), GLASS);
    }
}

/// Over the tail, on two supports.
pub(super) fn wing(builder: &mut Builder, hull: &Hull, car: &CarInfo) {
    let (tail, half) = (hull.tail(), 0.5 * car.width - 0.09);
    let slices = [
        slice(tail - 0.03, 1.150, 1.160, half),
        slice(tail + 0.10, 1.105, 1.140, half),
        slice(tail + 0.25, 1.090, 1.115, half),
        slice(tail + 0.30, 1.095, 1.105, half),
    ];
    for i in 1..slices.len() {
        builder.solid(0.0, slices[i - 1], slices[i], DARK);
    }
    builder.pair(half, slice(tail - 0.05, 1.00, 1.19, 0.007), slice(tail + 0.33, 1.03, 1.15, 0.007), PAINT);
    builder.pair(0.36, slice(tail + 0.08, 1.05, 1.11, 0.012), slice(tail + 0.26, 0.76, 1.095, 0.012), DARK);
    builder.pair(0.36, slice(tail + 0.26, 0.76, 1.095, 0.012), slice(tail + 0.42, 0.76, 0.84, 0.012), DARK);
}
