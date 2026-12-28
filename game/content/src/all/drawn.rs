//! The tracks that players draw themselves. `tools/track/maker.py` shows a page for that in the browser, and is a program of
//! its own beside the game. It copies a finished track among the player's own ones, and leaves a note of it.

use std::fs;
use std::path::Path;

const NOTE: &str = "new-track.txt";

/// The words that start it, if this copy of the game can. `top` has the folder `tools`, and in it Python for Windows. Linux
/// has its own. The program doesn't work on a Mac yet.
pub fn maker(top: &str, data: &str) -> Option<Vec<String>> {
    let script = format!("{top}/tools/track/maker.py");
    if cfg!(target_os = "macos") || !Path::new(&script).is_file() {
        return None;
    }
    let drawings = format!("{data}/drawings");
    Some(vec![python(top)?, whole(&script), String::from("--game"), String::from("--player"), whole(data), String::from("--out"), whole(&drawings)])
}

fn python(top: &str) -> Option<String> {
    let is_there = |path: &String| Path::new(path).is_file();
    if cfg!(windows) {
        return Some(format!("{top}/tools/python/python.exe")).filter(is_there).map(|path| whole(&path));
    }
    let folders = std::env::var("PATH").ok()?;
    folders.split(':').map(|folder| format!("{folder}/python3")).find(is_there)
}

/// From the root on, as Windows writes it, since it finds no program by another path.
#[cfg(windows)]
fn whole(path: &str) -> String {
    std::path::absolute(path).ok().and_then(|path| path.to_str().map(String::from)).unwrap_or(String::from(path))
}

/// The program starts in the game's folder, so any path is good there.
#[cfg(not(windows))]
fn whole(path: &str) -> String {
    String::from(path)
}

/// The track that has come from there since the last call.
pub fn take_new(data: &str) -> Option<String> {
    let note = format!("{data}/{NOTE}");
    let text = fs::read_to_string(&note).ok()?;
    // A note that stays would give the same track for ever.
    fs::remove_file(&note).ok()?;
    let name = text.trim();
    Some(format!("{data}/tracks/{name}/{name}.track"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_track_is_taken_once() {
        let data = format!("{}/trailbrake-drawn-{}", std::env::temp_dir().display(), std::process::id());
        let _ = fs::remove_dir_all(&data);
        fs::create_dir_all(&data).unwrap();
        assert!(take_new(&data).is_none());
        fs::write(format!("{data}/{NOTE}"), "mein-oel\n").unwrap();
        assert!(take_new(&data) == Some(format!("{data}/tracks/mein-oel/mein-oel.track")));
        assert!(take_new(&data).is_none());
        let _ = fs::remove_dir_all(&data);
    }

    #[test]
    fn without_its_files_there_is_no_maker() {
        assert!(maker("no such folder", "data").is_none());
    }
}
