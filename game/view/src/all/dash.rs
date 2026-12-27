//! The display in the car: small glowing signs in the plane of its glass. What they say is the caller's.

use math::{Mat3, Mat4, Vec3};
use tb_types::{Draw, Mesh};

use super::pose::Pose;

/// Where the signs lie, just above the glass of the display, in m from the body's centre of mass.
#[derive(Clone, Copy, Debug)]
pub struct Display {
    pub middle: Vec3,
    /// To the driver's right, and up. Both have length 1, with a right angle between them.
    pub right: Vec3,
    pub up: Vec3,
    /// Half its width and its height.
    pub half: [f64; 2],
}

/// A letter or another flat thing on the glass. Its mesh faces z, with x to the driver's right and y up. Lengths are in mm.
#[derive(Clone, Copy, Debug)]
pub struct Sign {
    pub mesh: Mesh,
    /// Where the mesh's origin is, from the middle of the glass.
    pub x: f64,
    pub y: f64,
    /// By how much the mesh is larger.
    pub width: f64,
    pub height: f64,
    /// Linear.
    pub colour: [f32; 3],
}

/// In the order of `signs`, so that the graphics card can draw all of one mesh at once. `glass` is the size that they are
/// made for, in mm.
pub(super) fn draws(draws: &mut Vec<Draw>, display: &Display, signs: &[Sign], glass: [f64; 2], pose: &Pose, eye: Vec3) {
    let Display { middle, right, up, half } = *display;
    let scale = (2.0 * half[0] / glass[0]).min(2.0 * half[1] / glass[1]);
    let turn = |way: Vec3| pose.body.orientation.rotate(way);
    let middle = pose.body.position - eye + turn(middle);
    let (right, up) = (turn(right), turn(up));
    let out = right.cross(up);
    for sign in signs {
        let position = middle + right * (sign.x * scale) + up * (sign.y * scale);
        // The glass is flat, and so are they.
        let axes = Mat3 { x: right * (sign.width * scale), y: up * (sign.height * scale), z: out * scale };
        let [red, green, blue] = sign.colour;
        draws.push(Draw::new(sign.mesh, Mat4::of(&axes, position).to_f32(), [red, green, blue, 1.0]));
    }
}
