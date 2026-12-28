//! From how far, and up to how far, each look of something shows.

use std::ops::Range;

use benskin_sim::{cars::SHOWS, quality::Level};
use bevy::{
    camera::visibility::VisibilityRange,
    prelude::{DetectChanges, Res},
};

use super::{afar, far::far_until, light_copies::is_only_food};
use crate::{
    quality::QualityChoice,
    town_look::{Look, Reach},
};

/// A rider sees wheels turn up to here at least, in metres.
const ROLLS_WITHIN: f32 = 18.0;
/// A look goes and the next one comes little by little, from this share of the distance on. Anything that
/// is there at once catches the eye.
const FADES: f32 = 0.85;
/// The patches on the ground show at least and at most this far, in metres. They fade out on the way.
const PATCHES_SHOW: (f32, f32) = (12.0, 70.0);
/// So much further on the levels from Strong up.
const PATCHES_SHOW_FURTHER: f32 = 2.0;

/// From here on, a detailed building shows its copy for afar, in metres. The one before goes little by little
/// before. The scripts that make the copy count on it: see `scripts/buildings/afar.py` in `benskin-assets`.
pub(super) const FROM_AFAR: f32 = 260.0;
/// The same for the copy that shows halfway.
pub(super) const FROM_HALFWAY: f32 = 130.0;

/// From how far one of the looks shows, and up to how far.
pub(super) fn range(look: Look, detail: u8, level: Level, drives: bool) -> VisibilityRange {
    let Reach { mut whole, mut middle } = look.reach(level);
    if drives {
        // Only the whole model has wheels that turn.
        whole = whole.max(ROLLS_WITHIN);
        // The last look needs its own room before a car is gone.
        middle = middle.min(SHOWS * FADES);
    }
    let (start_margin, end_margin) = match detail {
        0 => (0.0..0.0, fade(whole)),
        1 if afar::file_of(look).is_some() => (fade(whole), fade(FROM_HALFWAY)),
        afar::HALFWAY => (fade(FROM_HALFWAY), fade(FROM_AFAR)),
        1 => (fade(whole), fade(middle)),
        afar::AFAR => (fade(FROM_AFAR), fade(middle)),
        // What is in no mesh of the far town ends where that does.
        _ => {
            let last = look.last_seen(level).unwrap_or(far_until(level));
            // A car comes and goes farther away than this.
            (fade(middle), fade(if drives { last.min(SHOWS) } else { last }))
        }
    };
    VisibilityRange { start_margin, end_margin, use_aabb: false }
}

/// Which looks something has of its own, the nearest first.
pub(super) fn looks_of(look: Look, drives: bool) -> Range<u8> {
    // `food.rs` shows food from near.
    let first = u8::from(is_only_food(look));
    // The kiosk and the workshop are not on the list of what stands on the map.
    let is_joined =
        !drives && !look.stands_alone() && !matches!(look, Look::Kiosk | Look::Workshop);
    first..if is_joined { 2 } else { 3 }
}

pub(super) fn quality_changed(choice: Option<Res<QualityChoice>>) -> bool {
    choice.is_some_and(|choice| choice.is_changed())
}

/// Where something goes little by little that nobody sees from `end` on.
pub(crate) fn fade(end: f32) -> Range<f32> {
    end * FADES..end
}

/// How far away the patch of a look is gone. There it is a thin line.
pub(super) fn patch_reach(look: Look, level: Level) -> f32 {
    let further = if level >= Level::Strong { PATCHES_SHOW_FURTHER } else { 1.0 };
    further * look.reach(level).whole.clamp(PATCHES_SHOW.0, PATCHES_SHOW.1)
}
