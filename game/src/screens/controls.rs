//! What one needs to drive off, in brief. The settings have all controls.

use crate::game::Game;
use input::Control;
use menu::{Device, Item};
use settings::Names;

const PRACTISE: &str = "Practise from here";

/// The gamepad's button if it has one for this, or the keys.
pub(super) fn presses(device: Device, names: &Names, control: Control) -> String {
    match (device, names.button(control)) {
        (Device::Gamepad(_), button) if button != "-" => String::from(button),
        _ => names.keys(control),
    }
}

/// The most important ones on this device.
pub(super) fn in_brief(game: &Game) -> Vec<Item> {
    let (device, names) = (game.device, &game.names);
    let mut items = vec![Item::heading("Controls")];
    let lines = if let Device::Gamepad(_) = device {
        [
            ("Steer", String::from("Left stick")),
            ("Throttle", String::from("Right trigger")),
            ("Brake", String::from("Left trigger")),
            ("Shift up, down", format!("{}, {}", names.button(Control::ShiftUp), names.button(Control::ShiftDown))),
            ("Back on the track", String::from(names.button(Control::Recover))),
            (PRACTISE, String::from(names.button(Control::Practise))),
            ("Pause", String::from(names.start())),
        ]
    } else {
        [
            ("Steer", format!("{} and {}", names.key(Control::Left), names.key(Control::Right))),
            ("Throttle", names.keys(Control::Throttle)),
            ("Brake", names.keys(Control::Brake)),
            ("Shift up, down", format!("{}, {}", names.key(Control::ShiftUp), names.key(Control::ShiftDown))),
            ("Back on the track", names.keys(Control::Recover)),
            (PRACTISE, names.keys(Control::Practise)),
            ("Pause", format!("Escape or {}", names.key(Control::Pause))),
        ]
    };
    for (control, place) in &lines {
        if game.options.demo && *control == PRACTISE {
            continue;
        }
        items.push(Item::fact(control, place));
    }
    items
}
