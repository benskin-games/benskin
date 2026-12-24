//! The keys that the player cannot give to something else. The settings have a row for most of them.

use benskin_sim::story::Language;
use bevy::prelude::*;

use crate::settings_page::in_language;

/// Picks the low tier.
pub const LOW_TIER: KeyCode = KeyCode::Digit1;
/// Picks the medium tier.
pub const MEDIUM_TIER: KeyCode = KeyCode::Digit2;
/// Picks the high tier.
pub const HIGH_TIER: KeyCode = KeyCode::Digit3;
/// Goes to the next tier.
pub const NEXT_TIER: KeyCode = KeyCode::F1;
/// Swaps what the thumbs do.
pub const SWAP_THUMBS: KeyCode = KeyCode::F2;
/// Goes to the next look speed.
pub const LOOK_SPEED: KeyCode = KeyCode::F3;
/// Turns looking up and down upside down.
pub const LOOK_UPSIDE_DOWN: KeyCode = KeyCode::F4;
/// Skips to the next change of weather, in a build for the team.
pub const NEXT_WEATHER: KeyCode = KeyCode::KeyN;
/// Skips one hour, in a build for the team.
pub const NEXT_HOUR: KeyCode = KeyCode::KeyH;

/// What this key always does.
pub(crate) fn job(key: KeyCode, language: Language) -> Option<&'static str> {
    let (french, english) = match key {
        LOW_TIER | MEDIUM_TIER | HIGH_TIER | NEXT_TIER => ("Image", "Picture"),
        SWAP_THUMBS => ("Pouces", "Thumbs"),
        LOOK_SPEED => ("Vitesse du regard", "Look speed"),
        LOOK_UPSIDE_DOWN => ("Haut et bas", "Up and down"),
        NEXT_WEATHER if cfg!(debug_assertions) => ("Météo", "Weather"),
        NEXT_HOUR if cfg!(debug_assertions) => ("Heure", "Hour"),
        _ => return None,
    };
    Some(in_language(language, french, english))
}
