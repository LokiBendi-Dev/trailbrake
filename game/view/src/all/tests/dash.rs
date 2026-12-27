//! The signs on the display in the car.

use super::*;

const SIGN: Mesh = Mesh(30);
const GLASS: [f64; 2] = [200.0, 100.0];

/// It leans back by a right angle's third or so, before the driver.
fn display() -> Display {
    Display { middle: vec3(0.5, 0.3, 0.2), right: vec3(0.0, -1.0, 0.0), up: vec3(0.6, 0.0, 0.8), half: [0.1, 0.05] }
}

fn viewer_with(display: Option<Display>) -> Viewer {
    let mut shapes = meshes_of(&car());
    shapes.places.display = display;
    let mut viewer = Viewer::new(&car(), shapes, WORLD);
    let sign = Sign { mesh: SIGN, x: 50.0, y: -20.0, width: 10.0, height: 30.0, colour: [0.1, 0.2, 0.3] };
    viewer.set_dash(vec![sign, Sign { x: 0.0, ..sign }], GLASS);
    viewer
}

fn signs(viewer: &mut Viewer, snapshot: &Snapshot) -> Vec<Draw> {
    let picture = look(viewer, snapshot, FRAME);
    picture.draws.into_iter().filter(|draw| draw.mesh == SIGN).collect()
}

#[test]
fn signs_lie_on_the_glass_of_a_car_that_is_turned() {
    let mut viewer = viewer_with(Some(display()));
    viewer.next_angle();
    let mut snapshot = moving(0.7, 20.0, 0.3);
    snapshot.body.orientation = snapshot.body.orientation.times(Quat::about(LEFT, 0.2));
    // On a glass of half the height, all is half as large.
    for (half, scale) in [([0.1, 0.05], 0.001), ([0.1, 0.025], 0.0005)] {
        let glass = Display { half, ..display() };
        viewer.shapes.places.display = Some(glass);
        let drawn = signs(&mut viewer, &snapshot);
        assert!(drawn.len() == 2);
        let turn = |way: Vec3| snapshot.body.orientation.rotate(way);
        let place = turn(glass.middle + glass.right * (50.0 * scale) - glass.up * (20.0 * scale));
        assert!(are_near(viewer.eye().unwrap() + place_of(&drawn[0]), snapshot.body.position + place, 1e-5));
        assert!(are_near(axis_of(&drawn[0], 0), turn(glass.right) * (10.0 * scale), 1e-7));
        assert!(are_near(axis_of(&drawn[0], 1), turn(glass.up) * (30.0 * scale), 1e-7));
        // They face the driver, or one would see the letters from behind, mirrored.
        assert!(axis_of(&drawn[0], 2).dot(place_of(&drawn[0])) < 0.0);
        assert!(drawn[0].tint == [0.1, 0.2, 0.3, 1.0] && drawn[0].flags == 0);
    }
}

#[test]
fn signs_are_there_for_the_drivers_eyes_alone() {
    let mut viewer = viewer_with(Some(display()));
    for _ in 0..4 {
        let is_inside = viewer.angle() == Angle::Cockpit;
        assert!(viewer.has_display() == is_inside);
        assert!(signs(&mut viewer, &at_rest()).len() == if is_inside { 2 } else { 0 });
        viewer.next_angle();
    }
    viewer.next_angle();
    // Neither from another camera, nor without a car, nor in one that has no display.
    viewer.set_shot(Some(Shot::Air { bearing: 0.0, other: None }));
    assert!(!viewer.has_display() && signs(&mut viewer, &at_rest()).is_empty());
    viewer.set_shot(None);
    viewer.set_absent(true);
    assert!(!viewer.has_display() && signs(&mut viewer, &at_rest()).is_empty());
    let mut other = viewer_with(None);
    other.next_angle();
    assert!(!other.has_display() && signs(&mut other, &at_rest()).is_empty());
}
