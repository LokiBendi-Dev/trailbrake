use super::*;
use crate::all::scene::Barrier;

const LENGTH: f64 = 900.0;

fn scene_of(text: &str) -> Scene {
    read_scene(text, LENGTH).unwrap()
}

/// What an oval has with all kinds of things beside it. `oval()` has walls on both sides.
pub(super) const FULL: &str = "\
[barriers]
columns = from, to, side, kind
700, 300, 1, 1
100, 200, 1, 2
400, 500, -1, 1
550, 600, -1, 2
[fences]
columns = from, to, side, height
0, 300, 1, 3
0, 300, -1, 3
[boards]
columns = from, to, side, up
20, 90, -1, 0
20, 90, 1, 1.2
[pits]
columns = from, to, side, floors
0, 900, 1, 2
[marshals]
columns = at, side
50, 1
120, -1
[masts]
columns = at, side
60, -1
[bridges]
columns = at
150
";

#[test]
fn a_stretch_may_go_over_the_line_and_the_last_row_counts() {
    let scene = scene_of(FULL);
    for (distance, side, kind) in [
        (800.0, 0, Barrier::Rail),
        (50.0, 0, Barrier::Rail),
        (150.0, 0, Barrier::Tyres),
        (250.0, 0, Barrier::Rail),
        (350.0, 0, Barrier::Concrete),
        (150.0, 1, Barrier::Concrete),
        (450.0, 1, Barrier::Rail),
    ] {
        assert!(scene.barrier(distance, side, LENGTH) == kind);
    }
}

#[test]
fn a_mistake_in_a_scene_is_told_with_its_line() {
    let file = |row: &str| format!("[barriers]\ncolumns = from, to, side, kind\n{row}\n");
    for row in ["-1, 5, 1, 1", "0, 901, 1, 1", "0, 5, 0, 1", "0, 5, 1, 3", "0, 5, 1, 1.5", "nan, 5, 1, 1"] {
        assert!(read_scene(&file(row), LENGTH).unwrap_err().line == 3);
    }
    assert!(read_scene("[walls]\ncolumns = from\n1\n", LENGTH).is_err());
    assert!(scene_of("").barriers.is_empty());
    // A file with too many would take forever to build.
    assert!(read_scene(&file(&"0, 5, 1, 1\n".repeat(201)), LENGTH).unwrap_err().line == 203);
    let boards = |count: usize| format!("[boards]\ncolumns = from, to, side, up\n{}", "0, 900, 1, 2\n".repeat(count));
    assert!(read_scene(&boards(3), LENGTH).is_ok() && read_scene(&boards(4), LENGTH).is_err());
}

/// Without sheets, people would be solid squares.
#[test]
fn what_needs_a_sheet_can_be_left_out() {
    let track = oval();
    let mut pieces = pieces(&track, &Scene::default());
    let count = pieces.len();
    leave_out_sheets(&mut pieces);
    assert!(pieces.len() < count && pieces.iter().all(|piece| piece.flags & Draw::LEAVES == 0));
}

/// Boards are 4 m wide, and in a bend a metre of the road is longer or shorter where they stand.
#[test]
fn boards_stand_side_by_side_also_in_a_bend() {
    let read = |rows: &str, track: &Track| {
        let text = format!("[boards]\ncolumns = from, to, side, up\n{rows}");
        read_scene(&text, track.parts().lay.line.length).unwrap()
    };
    let walls = "[walls]\ncolumns = from, to, side, offset, height\n0, 600, 1, 9, 1\n0, 600, -1, 14, 1\n";
    let track = parse_track(&hairpins(30.0, walls)).unwrap();
    for along in &read("280, 380, 1, 1\n280, 380, -1, 1\n", &track).boards {
        let middles = signs::middles(&track.parts(), along, 1.5);
        assert!(middles.len() > 10);
        let places: Vec<Vec3> = middles.iter().map(|&at| signs::behind_wall(&track.parts(), at, along.side, 1.5).unwrap()).collect();
        // Straight from one to the next, which is 4.25 m along a bend of 4.5 m at least.
        assert!(places.windows(2).all(|two| (4.09..4.26).contains(&(two[1] - two[0]).length())));
    }
    // A row of 4 m has room for just one, also where a wall begins, as at 400 and 890 m. The oval's straights bend a little.
    let track = oval();
    for from in [400, 500, 890] {
        let mut pieces = Vec::new();
        signs::boards(&track.parts(), &read(&format!("{from}, {}, 1, 1\n", from + 4), &track), &mut pieces);
        // The picture, and what holds it.
        assert!(pieces.len() == 2 && pieces.iter().any(|piece| piece.flags & Draw::LEAVES != 0 && piece.shape.vertices.len() == 4));
    }
}
