mod drawn;
mod images;
mod posts;
mod ribs;
mod tracks;

use super::*;
use math::vec3;
use tb_types::{Road, Segment};
use track::parse_track;
use track::parts::wave;
use tracks::{Dice, beside, hairpins, oval, ribbed_oval, ribbed_pins};
