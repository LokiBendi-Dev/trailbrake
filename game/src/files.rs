//! Cars and tracks from their files, and what the picture needs of them. Whatever may take longer than a frame has a
//! thread of its own.

use crate::bodywork::{CarShapes, Models};
use crate::complain;
use replay::{CarFile, TrackFile};
use sim::Car;
use std::fmt::Display;
use std::thread::{self, JoinHandle};
use tb_types::CarInfo;
use scenery::{ImageFile, Piece, Scene, Tree, TreeShape};
use tb_types::Images;
use track::Track;

/// A valid car with all that the main thread needs of it.
pub struct NewCar {
    pub car: Car,
    /// See `laps::number_of_car`.
    pub number: u64,
    /// `None` if it is too long for a recording.
    pub file: Option<CarFile>,
    /// What its file says.
    pub text: String,
    pub info: CarInfo,
    pub shapes: CarShapes,
}

/// The message of a failure begins with the file and the line.
pub fn read_car(path: &str, models: &Models) -> Result<NewCar, String> {
    let (car, text) = parsed("car", path, car_file::parse_car)?;
    let info = sim::info(&car);
    let shapes = models.find(path, &info);
    let file = CarFile::new(&text);
    if file.is_none() {
        complain(&format!("{path} is too long to be recorded, so the drive isn't"));
    }
    Ok(NewCar { car, number: laps::number_of_car(&text), file, text, info, shapes })
}

pub struct NewTrack {
    pub track: Track,
    /// See `laps::number_of_track`.
    pub number: u64,
    pub file: TrackFile,
    /// What stands beside it.
    pub scene: Scene,
}

pub fn read_track(path: &str) -> Result<NewTrack, String> {
    let (track, text) = parsed("track", path, track::parse_track)?;
    let (_, name) = parts(path);
    let scene = read_scene(path, &track);
    Ok(NewTrack { track, number: laps::number_of_track(&text), file: TrackFile::new(name, text.as_bytes()), scene })
}

/// From the file beside the track's that ends in `.scene`. Without a good one, there are only walls and stands.
fn read_scene(path: &str, track: &Track) -> Scene {
    let path = format!("{}.scene", path.strip_suffix(".track").unwrap_or(path));
    if !std::path::Path::new(&path).exists() {
        return Scene::default();
    }
    let read = std::fs::read_to_string(&path).map_err(|error| error.to_string());
    match read.and_then(|text| scenery::read_scene(&text, track.info().length).map_err(|error| error.to_string())) {
        Ok(scene) => scene,
        Err(error) => {
            complain(&format!("{path}: {error}, so there is little beside the track"));
            Scene::default()
        }
    }
}

/// The folder that a path names, if it does, and the file's name. Windows takes two characters between them.
pub fn parts(path: &str) -> (Option<&str>, &str) {
    match path.rfind(|c: char| c == '/' || c == std::path::MAIN_SEPARATOR) {
        Some(at) => (Some(&path[..at]), &path[at + 1..]),
        None => (None, path),
    }
}

/// The name of a file without its folder and its ending.
pub fn stem(path: &str) -> &str {
    let (_, name) = parts(path);
    name.rsplit_once('.').map_or(name, |(stem, _)| stem)
}

/// With the file's text.
fn parsed<T, E: Display>(
    what: &str,
    path: &str,
    parse: impl Fn(&str) -> Result<T, E>,
) -> Result<(T, String), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return Err(format!("can't read the {what} file {path}: {error}")),
    };
    match parse(&text) {
        Ok(it) => Ok((it, text)),
        Err(error) => Err(format!("{path}: {error}")),
    }
}

/// Something that a thread makes while the main thread goes on.
pub struct Making<T> {
    thread: JoinHandle<T>,
}

impl<T> Making<T> {
    pub fn is_done(&self) -> bool {
        self.thread.is_finished()
    }

    /// Waits for it if it isn't done.
    pub fn take(self) -> Result<T, String> {
        self.thread.join().map_err(|_| String::from("a thread ended early"))
    }
}

/// Reads a car's file, and its model's, beside the game.
pub fn start_reading(path: &str, models: &Models) -> Making<Result<NewCar, String>> {
    let (path, models) = (String::from(path), models.clone());
    Making { thread: thread::spawn(move || read_car(&path, &models)) }
}

/// A track with its picture.
pub struct Built {
    pub track: NewTrack,
    pub pieces: Vec<Piece>,
    pub images: Vec<ImageFile>,
    /// `None` if there is nothing to make them of. Plain ones are among the pieces then.
    pub woods: Option<NewWoods>,
}

pub struct NewWoods {
    pub shapes: Vec<TreeShape>,
    pub trees: Vec<Tree>,
}

/// The backend holds 4096 meshes, and trees and cars need some of them.
const MOST_PIECES: usize = 3600;

/// Makes the picture of a track. `images` is the folder of the images that its surfaces are made of.
pub fn start_building(track: NewTrack, images: &str) -> Making<Built> {
    let folder = String::from(images);
    Making {
        thread: thread::spawn(move || {
            let images = read_images(&folder);
            // Without the holes of their sheets, leaves and people would be solid squares.
            let has_sheets = images.iter().any(|file| file.kind == Images::Sheet && file.layers == scenery::SHEETS);
            let shapes = if has_sheets { read_trees(&folder) } else { None };
            let woods = shapes.map(|shapes| NewWoods { shapes, trees: scenery::trees(&track.track) });
            let mut plain = if woods.is_none() { scenery::plain_trees(&track.track) } else { Vec::new() };
            let mut pieces = scenery::pieces(&track.track, &track.scene);
            let count = pieces.len() + plain.len();
            if count > MOST_PIECES {
                complain(&format!("the track has {count} parts, which is too many, so there is little beside it"));
                pieces = scenery::pieces(&track.track, &scenery::Scene::default());
            }
            if !has_sheets {
                scenery::leave_out_sheets(&mut pieces);
            }
            pieces.append(&mut plain);
            Built { track, pieces, images, woods }
        }),
    }
}

/// Without a good file, what it is for has plain colours.
fn read_images(folder: &str) -> Vec<ImageFile> {
    let mut images = Vec::new();
    if !std::path::Path::new(folder).is_dir() {
        complain(&format!("there are no images in {folder}, so surfaces are plain"));
        return images;
    }
    for name in ["colour", "normal", "sheet"] {
        let path = format!("{folder}/{name}.images");
        let read = match std::fs::read(&path) {
            Ok(bytes) => ImageFile::read(bytes).map_err(String::from),
            Err(error) => Err(error.to_string()),
        };
        match read {
            Ok(file) => images.push(file),
            Err(error) => complain(&format!("no images from {path}, so their surfaces are plain: {error}")),
        }
    }
    images
}

fn read_trees(folder: &str) -> Option<Vec<TreeShape>> {
    let path = format!("{folder}/trees.shapes");
    let read = std::fs::read(&path).map_err(|error| error.to_string());
    match read.and_then(|bytes| scenery::read_trees(&bytes).map_err(String::from)) {
        Ok(shapes) if shapes.len() == scenery::KINDS => Some(shapes),
        Ok(_) => {
            complain(&format!("{path} is of another version, so trees are plain"));
            None
        }
        Err(error) => {
            complain(&format!("no trees from {path}, so they are plain: {error}"));
            None
        }
    }
}
