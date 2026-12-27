//! Cameras for those who watch.

use super::light::{is_in, within};
use super::others::{at, count, stage, OTHER_BODY};
use super::world::eye_of;
use super::*;

/// Where a place of the world is in the picture: right and down from the middle, each -1 to 1. `None` behind the camera.
fn seen(viewer: &Viewer, picture: &Picture, place: Vec3) -> Option<(f64, f64)> {
    let (right, down, depth) = project(&picture.camera, place - viewer.eye().unwrap());
    if depth > 0.1 { Some((right, down)) } else { None }
}

fn is_whole(viewer: &Viewer, picture: &Picture, car: Vec3) -> bool {
    let corners = [(2.0, 0.9), (2.0, -0.9), (-2.0, 0.9), (-2.0, -0.9)];
    corners.iter().all(|(x, y)| {
        seen(viewer, picture, car + vec3(*x, *y, 0.0)).is_some_and(|(right, down)| right.abs() < 1.0 && down.abs() < 1.0)
    })
}

#[test]
fn both_cars_of_a_fight_are_in_the_picture() {
    let beside = vec3(30.0, 20.0, 9.0);
    let shots = [
        Shot::Beside { eye: beside, other: Some(0) },
        Shot::Air { bearing: 1.0, other: Some(0) },
        Shot::Air { bearing: -2.5, other: Some(0) },
        Shot::Fight { other: 0, is_ahead: false },
        Shot::Fight { other: 0, is_ahead: true },
    ];
    for shot in shots {
        // Ahead, behind, and side by side while one passes the other.
        for (x, y) in [(30.0, 1.0), (12.0, -3.0), (5.0, 0.0), (1.0, 2.5), (0.0, -2.5), (-1.0, 2.5), (-6.0, 0.0), (-25.0, 3.0)] {
            let (mut viewer, own) = stage();
            viewer.set_others([at(&own, x, y)]);
            viewer.set_shot(Some(shot));
            let picture = look(&mut viewer, &own, FRAME);
            let place = own.body.position;
            assert!(is_finite(&picture) && count(&picture, BODY_MESH) == 1 && count(&picture, OTHER_BODY) == 1);
            assert!(is_whole(&viewer, &picture, place), "{shot:?}, {x} {y}");
            assert!(is_whole(&viewer, &picture, place + vec3(x, y, 0.0)), "{shot:?}, the other at {x} {y}");
        }
    }
}

/// While one car passes the other, the camera never jumps.
#[test]
fn a_pass_moves_the_camera_evenly() {
    for is_ahead in [false, true] {
        let (mut viewer, own) = stage();
        viewer.set_shot(Some(Shot::Fight { other: 0, is_ahead }));
        let mut before: Option<Vec3> = None;
        for i in 0..=400 {
            // 0.1 m from one picture to the next, against the other car.
            viewer.set_others([at(&own, 20.0 - 0.1 * i as f64, 2.4)]);
            look(&mut viewer, &own, FRAME);
            let eye = viewer.eye().unwrap();
            assert!(before.is_none_or(|before| (eye - before).length() < 0.25), "{i}");
            before = Some(eye);
        }
    }
}

/// The one that it was to show has gone, so it films the one that is there.
#[test]
fn without_the_other_car_there_is_still_a_picture() {
    for shot in [
        Shot::Beside { eye: vec3(30.0, 20.0, 9.0), other: Some(3) },
        Shot::Air { bearing: 0.0, other: Some(3) },
        Shot::Fight { other: 3, is_ahead: true },
    ] {
        let (mut viewer, own) = stage();
        viewer.set_shot(Some(shot));
        let picture = look(&mut viewer, &own, FRAME);
        assert!(is_finite(&picture) && is_whole(&viewer, &picture, own.body.position));
    }
}

#[test]
fn the_helicopter_flies_beside_the_car_and_above_it() {
    for bearing in [0.0, 2.0, 4.0] {
        let (mut viewer, own) = stage();
        viewer.set_shot(Some(Shot::Air { bearing, other: None }));
        let picture = look(&mut viewer, &own, FRAME);
        let way = viewer.eye().unwrap() - own.body.position;
        assert!(way.z >= 30.0 && way.z <= 60.0 && near(math::wrap_half(way.y.atan2(way.x) - bearing), 0.0, 1e-9));
        let (right, down) = seen(&viewer, &picture, own.body.position).unwrap();
        assert!(right.abs() < 0.01 && down.abs() < 0.05);
    }
}

#[test]
fn a_still_camera_stays_where_it_is() {
    let (mut viewer, own) = stage();
    let (eye, target) = (vec3(-20.0, 15.0, 10.0), vec3(0.0, 0.0, 7.5));
    viewer.set_shot(Some(Shot::Still { eye, target, field: 40.0 }));
    let first = look(&mut viewer, &own, FRAME);
    let (right, down) = seen(&viewer, &first, target).unwrap();
    assert!(near(right, 0.0, 1e-6) && near(down, 0.0, 1e-6));
    let later = look(&mut viewer, &moved(&own, vec3(6.0, 0.0, 0.0)), FRAME);
    assert!(first.camera.view_projection == later.camera.view_projection && viewer.eye() == Some(eye));
    // In the ground, it stands on it.
    viewer.set_shot(Some(Shot::Still { eye: vec3(5.0, 5.0, -90.0), target, field: 40.0 }));
    look(&mut viewer, &own, FRAME);
    assert!(viewer.eye().unwrap().z > 6.5);
}

/// The same car at the same distance.
#[test]
fn a_long_lens_shows_a_far_car_with_its_cabin() {
    let (mut viewer, own) = stage();
    viewer.set_others([at(&own, 5.0, 0.0)]);
    let eye = vec3(0.0, 100.0, 9.0);
    for (field, cabins) in [(60.0, 0), (6.0, 1)] {
        viewer.set_shot(Some(Shot::Still { eye, target: own.body.position, field }));
        let picture = look(&mut viewer, &own, FRAME);
        assert!(count(&picture, OTHER_BODY) == 1 && count(&picture, CABIN) == cabins, "{field}");
    }
}

#[test]
fn the_finest_shadows_reach_both_cars_of_a_fight() {
    for shot in [Shot::Fight { other: 0, is_ahead: false }, Shot::Beside { eye: vec3(120.0, 30.0, 9.0), other: Some(0) }] {
        let (mut viewer, own) = stage();
        viewer.set_others([at(&own, 9.0, 2.0)]);
        viewer.set_shot(Some(shot));
        let picture = look(&mut viewer, &own, FRAME);
        let eye = eye_of(&picture, &own);
        for by in [ZERO, vec3(9.0, 2.0, 0.0)] {
            assert!(is_in(within(&picture.camera.light.maps[0], eye, own.body.position + by)));
        }
        let other = picture.draws.iter().find(|draw| draw.mesh == OTHER_BODY).unwrap();
        assert!(other.flags & Draw::MAPS[0] != 0);
    }
}

#[test]
fn a_car_that_is_away_is_not_in_the_picture() {
    let (mut viewer, own) = stage();
    viewer.set_absent(true);
    viewer.set_others([at(&own, 5.0, 3.0)]);
    let picture = look(&mut viewer, &own, FRAME);
    assert!(count(&picture, BODY_MESH) == 0 && count(&picture, WINDSCREEN) == 0 && count(&picture, OTHER_BODY) == 1);
    assert!(picture.camera.light.car_sizes[0][2] == 0.0);
    viewer.set_absent(false);
    assert!(count(&look(&mut viewer, &own, FRAME), BODY_MESH) == 1);
}

/// A camera that looks along x, as wide as high, with 1 m at a distance of 1 m to the edge.
#[test]
fn a_place_is_where_the_camera_shows_it() {
    let mut camera = Camera::blank([0.0; 4]);
    // To the right is -y, down is -z, and the depth is x.
    camera.view_projection = [0.0; 16];
    camera.view_projection[4] = -1.0;
    camera.view_projection[9] = -1.0;
    camera.view_projection[3] = 1.0;
    let at = |x: f64, y: f64, z: f64| in_window(&camera, vec3(x, y, z));
    assert!(at(10.0, 0.0, 0.0) == Some((0.0, 0.0)) && at(10.0, -5.0, 2.0) == Some((0.5, -0.2)));
    assert!(at(-10.0, 1.0, 0.0).is_none() && at(0.0, 0.0, 0.0).is_none() && at(f64::NAN, 0.0, 0.0).is_none());
}
