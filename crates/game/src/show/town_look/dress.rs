//! How each house is dressed: what is at its windows, on its walls and at its doors.

use bevy::prelude::*;

use crate::soup::{Dress, Panes};

const RED_CLOTH: [Color; 2] = [Color::srgb_u8(0xa8, 0x3a, 0x34), Color::srgb_u8(0xe0, 0xc4, 0x74)];
const BLUE_CLOTH: [Color; 2] = [Color::srgb_u8(0x2f, 0x5f, 0x96), Color::srgb_u8(0xe6, 0xdc, 0xc6)];

/// The detail of the model of this name. A thing that is no building has none.
pub(crate) fn dress_of(model: &str) -> Option<Dress> {
    let model = model.strip_prefix("building-")?;
    // The luggage and the road of a statue are no roof, and its patterns are no sheets.
    if model.starts_with("monument-") {
        return None;
    }
    let model = if model.starts_with("hill-house") { "hill-house" } else { model };
    let (model, is_second) = match model.strip_suffix("-2") {
        Some(first) => (first, true),
        None => (model, false),
    };
    let home = Dress { panes: Some(Panes::Louvres), has_current: true, ..Dress::ROOF };
    let masonry = Dress { is_masonry: true, has_grilles: true, ..home };
    Some(match model {
        "tin-house" => Dress { curtain: Some(BLUE_CLOTH), ..masonry },
        "room-row" => Dress { has_dish: is_second, ..masonry },
        "half-finished-home" => Dress { curtain: Some(RED_CLOTH), has_dish: !is_second, ..masonry },
        "villa" => {
            Dress { panes: Some(Panes::Sliding), has_coolers: true, has_dish: true, ..masonry }
        }
        "two-storey" | "flats" => Dress {
            panes: Some(Panes::Sliding),
            has_grilles: false,
            has_coolers: true,
            has_dish: true,
            ..masonry
        },
        "police-hut" => Dress { panes: Some(Panes::Louvres), ..masonry },
        "bank" => Dress { panes: Some(Panes::Sliding), has_coolers: true, ..Dress::ROOF },
        "merchant-house" => Dress { panes: Some(Panes::Louvres), ..Dress::ROOF },
        // Wooden shutters close these.
        "plank-house" | "earth-brick-house" | "brick-hipped-house" | "balcony-house" => {
            Dress { has_current: !is_second, panes: Some(Panes::Bare), ..home }
        }
        "stilt-house" => Dress { panes: Some(Panes::Louvres), ..Dress::ROOF },
        "veranda" => Dress { is_masonry: true, panes: Some(Panes::Louvres), ..Dress::ROOF },
        "shop-container" => Dress { is_steel: true, ..Dress::ROOF },
        _ => Dress::ROOF,
    })
}

/// The paints of the iron parts of the model of this name. Cloth, food, tyres and wood have others.
pub(crate) fn iron_of(model: &str) -> &'static [Srgba] {
    const BLUE: Srgba = rgb(0x34, 0x68, 0xb1);
    const CREAM: Srgba = rgb(0xec, 0xe1, 0xca);
    const GREY: Srgba = rgb(0x8c, 0x94, 0x97);
    let model =
        ["-light", "-simple"].iter().find_map(|end| model.strip_suffix(end)).unwrap_or(model);
    match model {
        "building-callbox" => const { &[rgb(0xe3, 0xb2, 0x2b)] },
        "prop-craft-gate" => &[BLUE],
        // With the rust that its file has already.
        "prop-drum" => const { &[BLUE, rgb(0x9c, 0x4d, 0x28)] },
        "prop-floodlight" => &[GREY],
        "prop-goal" | "prop-rubbish-fridge" => &[CREAM],
        "prop-grill" => const { &[rgb(0x29, 0x25, 0x24), GREY] },
        "prop-rubbish-container" => const { &[rgb(0x3f, 0x7c, 0x3a)] },
        "prop-site-mixer" => const { &[rgb(0xc6, 0x36, 0x2b)] },
        _ => &[],
    }
}

const fn rgb(red: u8, green: u8, blue: u8) -> Srgba {
    Srgba::rgb(red as f32 / 255.0, green as f32 / 255.0, blue as f32 / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_versions_of_a_house_have_windows_and_a_tree_or_a_statue_has_none() {
        let panes = |model| dress_of(model).map(|it| it.panes);
        assert_eq!(panes("building-room-row-2"), panes("building-room-row"));
        assert!(dress_of("building-tin-house").is_some_and(|it| it.panes.is_some()));
        assert!(dress_of("building-kiosk").is_some_and(|it| it.panes.is_none()));
        assert_eq!(dress_of("prop-palm"), None);
        assert_eq!(dress_of("building-monument-rider"), None);
    }
}
