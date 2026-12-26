//! What the savings call each thing on the bike and each of its parts.

use benskin_sim::{parts::Part, shop::Item};

pub(crate) fn item_name(item: Item) -> &'static str {
    match item {
        Item::Umbrella => "umbrella",
        Item::Padlock => "padlock",
        Item::Finish => "finish",
    }
}

pub(crate) fn part_name(part: Part) -> &'static str {
    match part {
        Part::Headlamp => "headlamp",
        Part::Wheel => "wheel",
        Part::Mudguard => "mudguard",
        Part::Seat => "seat",
        Part::Mirror => "mirror",
        Part::Engine => "engine",
        Part::Chain => "chain",
        Part::Brakes => "brakes",
        Part::Shocks => "shocks",
        Part::TailLamp => "tail_lamp",
    }
}
