use super::*;

/// What the light and the eye go by: each triangle looks up, each point of the mesh has the normal of the wheels' ground,
/// the blocks are red and white in turn, three ribs each and red first, and valleys are a quarter darker, less so where
/// the ribs fade.
#[test]
fn ribs_are_drawn_in_blocks_with_dark_valleys() {
    for track in [ribbed_oval(), ribbed_pins("0.008, 0.45")] {
        let (length, lay) = (track.info().length, track.parts().lay);
        // Trees and stands take light from the kerbs too.
        let canopy = canopy::Canopy::new(&track.parts(), &trees(&track, &Scene::default()));
        let (pieces, colours) = only_ribs(&track);
        let mut blocks = [0, 0];
        let mut darkest: f64 = 1.0;
        let place_of = |point: Vec3| {
            let mut near = Segment::UNKNOWN;
            track.place(point, &mut near).unwrap()
        };
        for piece in &pieces {
            let point = |index: u32| {
                let [x, y, z] = piece.shape.vertices[index as usize].position;
                piece.origin + vec3(x as f64, y as f64, z as f64)
            };
            for corners in piece.shape.indices.chunks(3) {
                let across = (point(corners[1]) - point(corners[0])).cross(point(corners[2]) - point(corners[0]));
                assert!(across.z > 0.0);
                let middle = (point(corners[0]) + point(corners[1]) + point(corners[2])) * (1.0 / 3.0);
                let place = place_of(middle);
                let side = if place.offset > 0.0 { 0 } else { 1 };
                let (segment, _) = lay.line.split(place.distance);
                let kerb = lay.kerb(segment, place.distance, side).unwrap();
                let ribs = kerb.ribs.as_ref().unwrap();
                // Of the kerb's ends, either may be a hair outside.
                let count = |distance: f64| {
                    let past = kerb.range.past(distance, length);
                    if past > kerb.range.reach { 0.0 } else { ribs.count(past).0 }
                };
                // A border between two blocks may lie 2 cm off, where the asphalt has its points.
                let blocks_so_far = count(place.distance) / 3.0;
                if (blocks_so_far - blocks_so_far.round()).abs() < 0.02 {
                    continue;
                }
                let block = blocks_so_far as usize % 2;
                blocks[block] += 1;
                for &corner in corners {
                    let at = point(corner);
                    let vertex = &piece.shape.vertices[corner as usize];
                    let mut near = Segment::UNKNOWN;
                    let normal = track.ground(at, &mut near).normal;
                    assert!((vertex.normal() - normal).length() < 0.01);
                    let height = track.under(at, &mut near).rib_height;
                    let distance = place_of(at).distance;
                    let valley = 1.0 - wave(count(distance)).0;
                    let depth = valley * height / ribs.height;
                    let shade = 1.0 - 0.12 * depth;
                    darkest = darkest.min(shade);
                    let open = (vertex.surface >> 8) as f64 / 255.0;
                    assert!((open - (1.0 - 0.45 * depth) * canopy.open_at(at.x, at.y)).abs() < 0.03);
                    for part in 0..3 {
                        assert!((vertex.colour[part] as f64 - shade * colours[block][part]).abs() < 0.01);
                    }
                }
            }
        }
        assert!(blocks[0] > 1000 && blocks[1] > 1000 && darkest < 0.89);
    }
}
