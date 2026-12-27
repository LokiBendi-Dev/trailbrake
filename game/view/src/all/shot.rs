//! Cameras for those who watch: beside the track, in the air, still, and for two cars at once.

use math::{clamp, vec3, Vec3, FORWARD, UP};
use tb_types::{Body, Camera, Road, Segment};

use super::camera::{degrees, Eye};
use super::follow::Follow;
use super::site::Site;

/// A camera that isn't fixed to the car. The places are in the world. `other` is a car by its place among
/// `Viewer::set_others` that has to be in the picture too, and one that isn't there doesn't count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shot {
    /// It stands there, turns with the car, and zooms so that the car keeps its size.
    Beside { eye: Vec3, other: Option<usize> },
    /// In the air beside the car. `bearing` is where it is, in rad from the world's x towards its y.
    Air { bearing: f64, other: Option<usize> },
    /// Low over the road behind the two cars, or ahead of them and looking back.
    Fight { other: usize, is_ahead: bool },
    /// It doesn't move. The target can't be straight above or below the eye. `field` is the angle from the picture's bottom
    /// to its top in degrees.
    Still { eye: Vec3, target: Vec3, field: f64 },
}

/// Half of the height that is seen at the car, in m.
const SHOWN: f64 = 3.2;
const SHOWN_FROM_AIR: f64 = 9.0;
/// The helicopter's place beside the car and above it, in m.
const ASIDE: f64 = 42.0;
const ABOVE: f64 = 38.0;
/// The least width of a picture in heights that shows all of its height. See `lens`.
const SHAPE: f64 = 1.3;
/// In a fight, the camera's place behind the last car or ahead of the first one, and above it, in m.
const BEHIND: f64 = 6.5;
const OVER: f64 = 2.3;
/// Two cars this far apart along the road in m show by themselves which way it goes. Side by side, only their heading does.
const APART: f64 = 10.0;
/// From here on in m, a still camera has its shadows around the car.
const FAR: f64 = 60.0;

impl Shot {
    pub(super) fn other(&self) -> Option<usize> {
        match *self {
            Shot::Beside { other, .. } | Shot::Air { other, .. } => other,
            Shot::Fight { other, .. } => Some(other),
            Shot::Still { .. } => None,
        }
    }

    /// The camera sees little but what is around the car.
    pub(super) fn is_far(&self, eye: &Eye, car: Vec3) -> bool {
        match self {
            Shot::Beside { .. } | Shot::Air { .. } => true,
            Shot::Fight { .. } => false,
            Shot::Still { .. } => {
                let way = car - eye.position;
                way.length() > FAR && way.dot(eye.forward) > 0.9 * way.length()
            }
        }
    }
}

/// `other` is where the other car is, if the shot wants one that is there.
pub(super) fn eye<R: Road>(shot: &Shot, body: &Body, other: Option<Vec3>, follow: &Follow, site: &Site<R>) -> Eye {
    // Another part of the road may be nearer to the camera than the car's.
    let away = Site { road: site.road, near: Segment::UNKNOWN };
    match *shot {
        Shot::Beside { eye, .. } => {
            let (forward, field) = framing(eye, body.position, other, SHOWN);
            Eye::new(eye, away.height(eye), forward, UP, clamp(field, degrees(1.5), degrees(75.0)))
        }
        Shot::Air { bearing, .. } => {
            // It doesn't bounce with the car.
            let car = vec3(body.position.x, body.position.y, follow.height());
            let eye = car + vec3(ASIDE * bearing.cos(), ASIDE * bearing.sin(), ABOVE);
            let (forward, field) = framing(eye, car, other, SHOWN_FROM_AIR);
            Eye::new(eye, away.height(eye), forward, UP, clamp(field, degrees(8.0), degrees(60.0)))
        }
        Shot::Fight { is_ahead, .. } => fight(body, other.unwrap_or(body.position), is_ahead, follow, site),
        Shot::Still { eye, target, field } => {
            let forward = target - eye;
            Eye::new(eye, away.height(eye), forward, UP, degrees(clamp(field, 1.0, 120.0)))
        }
    }
}

/// Where to look from `eye`, and with which field, so that the car is seen with this much around it, and the other one
/// isn't cut off.
fn framing(eye: Vec3, car: Vec3, other: Option<Vec3>, shown: f64) -> (Vec3, f64) {
    let way = car - eye;
    let share = |way: Vec3| shown / way.length().max(1.0);
    let Some(there) = other.map(|other| other - eye) else { return (way, 2.0 * share(way).atan()) };
    let (one, two) = (way.normalized_or(FORWARD), there.normalized_or(FORWARD));
    let middle = (one + two).normalized_or(one);
    // Both are equally far from the middle of the picture.
    let cos = clamp(middle.dot(one), 0.1, 1.0);
    let aside = (1.0 - cos * cos).sqrt() / cos;
    (middle, 2.0 * (aside / SHAPE + share(way).max(share(there))).atan())
}

/// All of it moves evenly, also while one car passes the other.
fn fight<R: Road>(body: &Body, other: Vec3, is_ahead: bool, follow: &Follow, site: &Site<R>) -> Eye {
    let heading = follow.direction();
    let way = other - body.position;
    let along = way.dot(heading);
    let way = if along < 0.0 { -way } else { way };
    let weight = clamp(along.abs() / APART, 0.0, 1.0);
    let ahead = vec3(heading.x, heading.y, 0.0) * 4.0 + way * weight;
    let ahead = ahead.normalized_or(heading);
    let middle = (body.position + other) * 0.5;
    let half = 0.5 * along.abs();
    let away = if is_ahead { ahead } else { -ahead };
    let nearest = middle + away * half;
    let position = site.out_of_walls(nearest, nearest + away * BEHIND + UP * OVER);
    // The near one stays above the lower edge, and the far one below the upper edge.
    let furthest = middle - away * half;
    let forward = (nearest - position).normalized_or(-away) + (furthest - position).normalized_or(-away);
    // Beside each other, both have to fit as well.
    let across = 0.5 * (way - ahead * way.dot(ahead)).length() + 1.6;
    let field = 2.0 * (across / (SHAPE * BEHIND)).atan();
    Eye::new(position, site.height(position), forward, UP, clamp(field, degrees(42.0), degrees(75.0)))
}

/// To the right and down from the middle, each -1 to 1 in the window. `None` behind the camera.
pub fn in_window(camera: &Camera, from_eye: Vec3) -> Option<(f64, f64)> {
    let m = &camera.view_projection;
    let row = |i: usize| {
        m[i] as f64 * from_eye.x + m[4 + i] as f64 * from_eye.y + m[8 + i] as f64 * from_eye.z + m[12 + i] as f64
    };
    let depth = row(3);
    if depth > 0.5 { Some((row(0) / depth, row(1) / depth)) } else { None }
}
