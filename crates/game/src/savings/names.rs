//! What the savings call each thing on the bike and each of its parts.

use benskin_sim::{
    parts::Part,
    shop::{Item, Kit},
};

/// The end of the name of a bike that stands at the shop, while the driver rides another one.
const PARKED: &str = "-parked";

pub(crate) fn item_name(item: Item) -> &'static str {
    match item {
        Item::Umbrella => "umbrella",
        Item::Padlock => "padlock",
        Item::Finish => "finish",
        Item::TrailBike => "trail-bike",
        Item::Scooter => "scooter",
        Item::Giant => "giant",
        Item::Keke => "keke",
        Item::Cargo => "cargo",
    }
}

/// One line with this word for each thing of a kit.
pub(super) fn kit_lines(word: &str, kit: Kit) -> String {
    let parked = |item: Item| item.bike().is_some_and(|bike| bike != kit.rides());
    let end = |item| if parked(item) { PARKED } else { "" };
    let has = Item::ALL.into_iter().filter(|&item| kit.has(item));
    has.map(|item| format!("{word} {}{}\n", item_name(item), end(item))).collect()
}

/// The kit with what such a line names. An unknown name changes nothing.
pub(super) fn with_line(kit: Kit, name: &str) -> Kit {
    let (name, is_parked) = name.strip_suffix(PARKED).map_or((name, false), |name| (name, true));
    let Some(item) = Item::ALL.into_iter().find(|&item| item_name(item) == name) else {
        return kit;
    };
    let has = kit.with(item);
    if is_parked { has.on(kit.rides()) } else { has }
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

#[cfg(test)]
mod tests {
    use benskin_sim::{bike_kind::BikeKind, theft::loan::Loan};

    use super::*;
    use crate::savings::Savings;

    #[test]
    fn the_game_remembers_which_of_two_bikes_the_player_rides() {
        let two = Kit::default().with(Item::Umbrella).with(Item::TrailBike);
        for kit in [Kit::default(), two, two.on(BikeKind::Taxi)] {
            let text = kit_lines("has", kit);
            let names = text.lines().filter_map(|line| line.strip_prefix("has "));
            assert_eq!(names.fold(Kit::default(), with_line), kit, "{text}");
        }
    }

    #[test]
    fn the_game_remembers_which_of_many_bikes_the_player_rides() {
        let bikes = Item::ALL.into_iter().filter(|item| item.bike().is_some());
        let all = bikes.fold(Kit::default(), Kit::with);
        for kit in BikeKind::ALL.map(|kind| all.on(kind)) {
            let text = kit_lines("has", kit);
            for lines in [text.lines().collect::<Vec<_>>(), text.lines().rev().collect()] {
                let names = lines.into_iter().filter_map(|line| line.strip_prefix("has "));
                assert_eq!(names.fold(Kit::default(), with_line), kit, "{text}");
            }
        }
    }

    #[test]
    fn a_game_saved_before_the_scooter_still_opens() {
        let old = with_line(Kit::default(), "trail-bike-parked");
        assert_eq!(old, Kit::default().with(Item::TrailBike).on(BikeKind::Taxi));
    }

    #[test]
    fn a_trail_bike_at_the_scrapyard_is_still_there_after_a_new_start() {
        let two = Kit::default().with(Item::TrailBike);
        for waits in [two, two.on(BikeKind::Taxi)] {
            let saved = Savings { loan: Loan::OldBike { waits }, ..Savings::default() };
            assert_eq!(Savings::from_text(&saved.to_text()), saved);
        }
    }
}
