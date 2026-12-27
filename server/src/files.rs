//! What the server reads: `server.txt`, the car, the track, and the version.

use std::path::Path;
use std::sync::Arc;

use driver::Origin;
use host::World;
use racecraft::Circuit;
use wire::{clean_name, content_of, MOST_TEXT};

use super::log::say;
use super::settings::{self, ServerFile};

const SETTINGS: &str = "server.txt";

/// Where the program is, by the word that started it.
pub fn folder_of(program: &str) -> String {
    match Path::new(program).parent().and_then(|folder| folder.to_str()) {
        Some(folder) if !folder.is_empty() => String::from(folder),
        _ => String::from("."),
    }
}

pub fn beside(folder: &str, name: &str) -> String {
    format!("{folder}/{name}")
}

fn read(path: &str) -> Result<String, String> {
    // As the game does: Git may have made the ends of the lines those of Windows, and players compare a number of the text.
    std::fs::read_to_string(path)
        .map(|text| text.replace('\r', ""))
        .map_err(|error| format!("{path}: {error}"))
}

/// Without a file beside the program, everything is as usual. One that is asked for has to be there.
pub fn read_settings(folder: &str, asked: Option<&str>) -> Result<ServerFile, String> {
    let path = asked.map_or(beside(folder, SETTINGS), String::from);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if asked.is_none() && error.kind() == std::io::ErrorKind::NotFound => {
            say(&format!("there is no {path}, so all settings are the usual ones"));
            String::new()
        }
        Err(error) => return Err(format!("{path}: {error}")),
    };
    settings::parse(&text).map_err(|error| format!("{path}: {error}"))
}

/// `car` is a file's name without its ending. The version is in a file beside the program, as with the game. Only the computer's drivers need the practised line,
/// which is beside the track.
pub fn read_world(folder: &str, content: &str, car: &str, track: &str, has_opponents: bool) -> Result<World, String> {
    let (name, track_name) = (car, String::from(track.strip_suffix(".track").unwrap_or(track)));
    let (car_path, track_path) = (format!("{content}/cars/{name}.car"), format!("{content}/tracks/{track}"));
    let (car, track) = (read(&car_path)?, read(&track_path)?);
    let origin = Origin::of(&track, &car);
    let version = std::fs::read_to_string(beside(folder, "version")).unwrap_or(String::from("development"));
    let content = content_of(&car, &track);
    let garage = car_file::parse_garage(&car).map_err(|error| format!("{car_path}: {error}"))?;
    let track = Arc::new(track::parse_track(&track).map_err(|error| format!("{track_path}: {error}"))?);
    let circuit = if has_opponents {
        let path = Path::new(&track_path).with_extension(format!("{name}.line")).display().to_string();
        let line = read(&path).map_err(|error| format!("{error}. Without this file there can't be `opponents` with this car on this track"))?;
        let circuit = Circuit::read(Arc::clone(&track), garage.car(), &line, &origin);
        Some(circuit.map_err(|error| format!("{path}: {error}"))?)
    } else {
        None
    };
    Ok(World {
        version: clean_name(&version, MOST_TEXT),
        car: String::from(name),
        track_name,
        content,
        garage,
        track,
        circuit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_is_that_of_the_program() {
        for (program, folder) in [("/opt/tb/trailbrake-server", "/opt/tb"), ("./server", "."), ("server", "."), ("", ".")] {
            assert_eq!(folder_of(program), folder);
        }
    }
}
