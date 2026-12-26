//! Which trees a picture shows, and in which of their shapes. From one distance to the next, one shape fades into the
//! other, so that no tree jumps.

use math::{Mat3, Mat4, Quat, UP, Vec3, clamp, vec3};
use tb_types::{Draw, Mesh};

use super::camera::{Eye, Lens};
use super::scenery::is_seen;
use super::shadows::Shadows;

/// So many shapes has each kind, from near to far.
pub const DISTANCES: usize = 3;

/// One kind of tree.
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    /// From near to far. Beyond the last one that is there, the tree isn't drawn.
    pub meshes: [Option<Mesh>; DISTANCES],
    /// Of its shapes above the foot, and to all sides, in m.
    pub height: f64,
    pub reach: f64,
}

/// A tree of the scenery.
#[derive(Clone, Copy, Debug)]
pub struct Tree {
    /// Its place in `Woods::kinds`.
    pub kind: usize,
    /// In the world.
    pub foot: Vec3,
    /// About the vertical, in rad.
    pub turn: f64,
    /// How many times as large as its shapes it is.
    pub size: f64,
    /// Its colours are times this.
    pub tint: [f64; 3],
}

#[derive(Clone, Debug, Default)]
pub struct Woods {
    pub kinds: Vec<Kind>,
    pub trees: Vec<Tree>,
}

/// Where a tree of `TALL` m changes from one shape to the next, in m, if the camera's angle is `USUAL`. A higher one
/// changes later, and so do all if the camera is zoomed in: what counts is how large it is in the picture.
const CHANGES: [f64; DISTANCES - 1] = [30.0, 110.0];
const TALL: f64 = 12.0;
/// `Lens::upward` for an angle of 60 degrees.
const USUAL: f64 = 1.732;
/// Bushes and ferns, which have no last shape, change and end at so many times their height.
const LOW_CHANGES: [f64; DISTANCES - 1] = [14.0, 75.0];
/// Of a change's distance, how much before and after it the two shapes fade.
const FADE: f64 = 0.12;
/// `Lens::pixels` of a picture of 1080 rows at the usual angle. A mirror has fewer, so its trees change earlier.
const USUAL_PIXELS: f64 = 540.0 * USUAL;

/// The shape for a tree at this distance, and how far it has faded into the next one, from 0 to 1. `None` if it is too far
/// away to be drawn. The distance is as many times the tree's height as the tree would have at the usual angle.
fn shape_at(kind: &Kind, distance: f64) -> Option<(usize, f64)> {
    let is_low = kind.meshes[DISTANCES - 1].is_none();
    for i in 0..DISTANCES {
        kind.meshes[i]?;
        if i + 1 == DISTANCES {
            return Some((i, 0.0));
        }
        let change = if is_low { LOW_CHANGES[i] } else { CHANGES[i] / TALL };
        let past = clamp((distance / change - (1.0 - FADE)) / (2.0 * FADE), 0.0, 1.0);
        if past < 1.0 {
            return Some((i, past));
        }
    }
    None
}

/// Those that the camera sees, and those that throw a shadow on what it sees. In a mirror there are no `shadows`, since
/// those are thrown already.
pub(super) fn draws(draws: &mut Vec<Draw>, woods: &Woods, eye: &Eye, lens: &Lens, shadows: Option<&Shadows>) {
    // One list for each mesh, since the backend draws the same mesh in a row at once.
    let mut lists: Vec<Vec<Draw>> = vec![Vec::new(); woods.kinds.len() * DISTANCES];
    // The nearest trees come first, since they hide the others.
    let mut order: Vec<(f64, usize)> = Vec::with_capacity(woods.trees.len());
    for (i, tree) in woods.trees.iter().enumerate() {
        order.push(((tree.foot - eye.position).length(), i));
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let zoom = match shadows {
        Some(_) => USUAL / lens.upward.max(1e-6),
        None => USUAL_PIXELS / lens.pixels.max(1.0),
    };
    for &(_, i) in &order {
        let tree = &woods.trees[i];
        let Some(kind) = woods.kinds.get(tree.kind) else { continue };
        let (height, reach) = (kind.height * tree.size, kind.reach * tree.size);
        let place = tree.foot - eye.position;
        let middle = place + UP * (0.5 * height);
        let radius = (0.25 * height * height + reach * reach).sqrt();
        let mut flags = match shadows {
            Some(shadows) => shadows.flags(tree.foot + UP * (0.5 * height), radius),
            None => 0,
        };
        if !is_seen(eye, lens, middle, radius) {
            if flags == 0 {
                continue;
            }
            flags |= Draw::UNSEEN;
        }
        let Some((shape, faded)) = shape_at(kind, middle.length() * zoom / height.max(0.1)) else { continue };
        let axes = Mat3::of(Quat::about(UP, tree.turn), vec3(tree.size, tree.size, tree.size));
        let transform = Mat4::of(&axes, place).to_f32();
        let [red, green, blue] = tree.tint;
        let mut add = |shape: usize, solid: f64, flags: u32| {
            if let Some(mesh) = kind.meshes[shape] {
                let tint = [red as f32, green as f32, blue as f32, solid as f32];
                lists[tree.kind * DISTANCES + shape].push(Draw { flags: flags | Draw::LEAVES, ..Draw::new(mesh, transform, tint) });
            }
        };
        if faded <= 0.0 {
            add(shape, 1.0, flags);
        } else if flags & Draw::UNSEEN != 0 {
            // Shadows don't fade.
            add(shape, 1.0, flags);
        } else {
            // The next one comes before this one goes, so that the sky never shows through both.
            add(shape, (2.0 - 2.0 * faded).min(1.0), flags);
            if shape + 1 < DISTANCES {
                add(shape + 1, (2.0 * faded).min(1.0), 0);
            }
        }
    }
    // The nearest shapes come first, since they hide the others.
    for shape in 0..DISTANCES {
        for kind in 0..woods.kinds.len() {
            draws.append(&mut lists[kind * DISTANCES + shape]);
        }
    }
}
