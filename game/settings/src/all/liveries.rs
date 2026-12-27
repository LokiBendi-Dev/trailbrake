//! The one list of the liveries that the player can choose. What each looks like is in `telling`, in the same order.
//!
//! A name in the file never gets another meaning, so a livery that is no longer wanted takes its name with it.

pub(super) const FILES: [&str; LIVERIES.len()] =
    ["orange", "blue", "red", "white", "green", "yellow", "black", "sky", "purple", "grey", "lime", "pink", "brown"];

/// What the player calls them, by their main colour.
pub const LIVERIES: [&str; 13] =
    ["Orange", "Blue", "Red", "White", "Green", "Yellow", "Black", "Sky blue", "Purple", "Grey", "Lime", "Pink", "Brown"];
