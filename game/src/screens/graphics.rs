//! What viewers of a race see besides the picture, each with a switch.

use super::{plain, side, Step};
use crate::game::Game;
use caption::{GapTo, Graphic, GRAPHICS};
use menu::{Answer, Id, Item, Kind, Page};

/// The graphics have the ids from here on, in their order.
const FIRST: Id = 1;
const GAPS: Id = 100;

/// The entry on other pages.
pub(super) fn entry(id: Id) -> Item {
    Item::button(id, "Graphics").with_help("What viewers see: the order, names, gaps, times and the map.")
}

pub(super) fn page(game: &Game) -> Page {
    let choice = &game.watching.graphics;
    let mut items = Vec::new();
    for (i, graphic) in GRAPHICS.into_iter().enumerate() {
        items.push(Item::new(FIRST + i as Id, graphic.name(), Kind::Switch(choice.has(graphic))).with_help(HELP[i]));
        if graphic == Graphic::Tower {
            let options = vec![String::from("To the leader"), String::from("To the car ahead")];
            let at = if choice.gap_to == GapTo::Leader { 0 } else { 1 };
            items.push(Item::new(GAPS, "Gaps", Kind::Choice { options, at }).with_help("G while you watch."));
        }
    }
    Page { subtitle: game.title(), back: Some(String::from("Back")), ..side("Graphics", items) }
}

/// In the order of the graphics.
const HELP: [&str; GRAPHICS.len()] = [
    "F1 while you watch.",
    "F2 while you watch. Also a new best lap.",
    "F3 while you watch. It stays for some seconds.",
    "F4 while you watch. It comes by itself when the one in the picture is close to another car.",
    "F5 while you watch. Also the gear, the steering and the tyres.",
    "F6 while you watch.",
    "F7 while you watch.",
    "F8 while you watch.",
];

pub(super) fn answer(answer: &Answer, game: &mut Game) -> Step {
    let choice = &mut game.watching.graphics;
    match answer {
        Answer::Switched(id, is_on) => {
            if let Some(graphic) = id.checked_sub(FIRST).and_then(|index| GRAPHICS.get(index as usize)) {
                choice.set(*graphic, *is_on);
            }
            Step::Stay
        }
        Answer::Picked(GAPS, at) => {
            choice.gap_to = if *at == 0 { GapTo::Leader } else { GapTo::Ahead };
            Step::Stay
        }
        _ => plain(answer),
    }
}
