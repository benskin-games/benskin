//! The leaves between the camera and the player go little by little, or a crown beside the road would
//! fill the whole picture. The shader knows where the camera is and that it looks at the player. Here it
//! learns only how far away the player is.

use bevy::prelude::*;

use super::leafy::{Leafy, PlantPaint};
use crate::{mirror::Eye, on_foot::Player, photo::takes_pictures, settings_page::Page};

/// Nearer than this, the camera looks out of the eyes of the driver, in metres.
const HIS_OWN_EYES: f32 = 1.6;
/// Further away, the camera does not follow the player, in metres.
const FURTHEST: f32 = 20.0;
/// The camera follows the player when it looks at them this exactly, as a cosine.
const LOOKS_AT_THEM: f32 = 0.85;
/// The shader learns of a new distance when it changes by this much, in metres: a change costs time.
const STEP: f32 = 0.5;

pub(super) struct ClearPlugin;

impl Plugin for ClearPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, clear);
    }
}

/// How far the way from the camera to the player is that no leaf may cover, or 0.
fn way(camera: &Transform, player: Vec3) -> f32 {
    let way = player - camera.translation;
    let long = way.length();
    let follows = (HIS_OWN_EYES..FURTHEST).contains(&long)
        && way.dot(*camera.forward()) > LOOKS_AT_THEM * long;
    if follows { long } else { 0.0 }
}

fn clear(
    camera: Option<Single<&Transform, Eye>>,
    player: Player,
    page: Option<Res<Page>>,
    paint: Res<PlantPaint>,
    mut leaves: ResMut<Assets<Leafy>>,
) {
    let Some(camera) = camera else { return };
    // Whoever takes a picture wants all of the tree.
    let long = if takes_pictures(page) { 0.0 } else { way(&camera, player.place().translation) };
    let is_new = |leaf: &Leafy| {
        let now = leaf.extension.bark.y;
        (now - long).abs() > STEP || (long == 0.0 && now != 0.0)
    };
    if leaves.get(&paint.leaves).is_some_and(is_new)
        && let Some(mut leaf) = leaves.get_mut(&paint.leaves)
    {
        leaf.extension.bark.y = long;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_camera_that_follows_the_player_looks_through_leaves() {
        let player = Vec3::new(3.0, 1.0, -2.0);
        let behind = player + Vec3::new(0.0, 4.0, 8.0);
        let follows =
            Transform::from_translation(behind).looking_at(player + Vec3::Y * 2.1, Vec3::Y);
        assert!((way(&follows, player) - behind.distance(player)).abs() < 0.01);
        let looks_away = Transform::from_translation(behind).looking_at(behind + Vec3::X, Vec3::Y);
        assert_eq!(way(&looks_away, player), 0.0);
        let his_eyes =
            Transform::from_translation(player + Vec3::Y).looking_to(Vec3::NEG_Z, Vec3::Y);
        assert_eq!(way(&his_eyes, player), 0.0);
        let far = Transform::from_translation(player + Vec3::Z * 60.0).looking_at(player, Vec3::Y);
        assert_eq!(way(&far, player), 0.0);
    }
}
