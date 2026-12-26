//! The food at the stalls. It wears a picture of real skins, which all of it shares. So near the player
//! it is a mesh of its own beside the rest of the stall, whose colours are in its corners.

use std::collections::HashMap;

use benskin_sim::quality::Level;
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::{
    Dressed, Looks, fade,
    light_copies::{food_of, light_copy},
    pictures, place_of,
};
use crate::{
    ground::Streamed,
    quality::{self, QualityChoice},
    town_look::Look,
};

/// The start of the names of its files.
pub(super) const PICTURE: &str = "food";

/// What each skin looks like from far, where the food has no picture: the smallest picture of the food.
/// Nothing else may load that file before, for `mipmaps.rs` takes away what it has read.
#[derive(Resource)]
pub(super) struct Colours {
    /// Until it is loaded or missing.
    file: Option<Handle<Image>>,
    image: Image,
}

impl FromWorld for Colours {
    fn from_world(world: &mut World) -> Self {
        let file = pictures::open(world.resource::<AssetServer>(), PICTURE, pictures::SIDES[0]);
        Self { file: Some(file), image: Image::default() }
    }
}

impl Colours {
    /// Whether the picture is there, or never comes.
    pub(super) fn are_known(&self) -> bool {
        self.file.is_none()
    }

    pub(super) fn of_the_skins(&self) -> Image {
        self.image.clone()
    }
}

pub(super) fn learn_the_colours(
    mut colours: ResMut<Colours>,
    (assets, images): (Res<AssetServer>, Res<Assets<Image>>),
) {
    let Some(file) = &colours.file else { return };
    if let Some(image) = images.get(file) {
        colours.image = image.clone();
        colours.file = None;
    } else if assets.load_state(file).is_failed() {
        colours.file = None;
    }
}

/// The food of the thing that it is a child of: 0 is the whole one, and 1 its light copy.
#[derive(Component, Clone, Copy)]
pub(super) struct Food(usize);

impl Food {
    /// From how far it shows, and up to how far.
    fn range(self, look: Look, level: Level) -> VisibilityRange {
        let far = look.reach(level).whole;
        let near = look.whole_food(level).min(far);
        let (start_margin, end_margin) =
            if self.0 == 0 { (0.0..0.0, fade(near)) } else { (fade(near), fade(far)) };
        VisibilityRange { start_margin, end_margin, use_aabb: false }
    }
}

/// What the food wears, from the plain material with its picture.
pub(super) fn skin(plain: StandardMaterial) -> StandardMaterial {
    StandardMaterial {
        // A ripe skin shines a little.
        perceptual_roughness: 0.65,
        // Leaves, cloth and bowls have no thickness.
        double_sided: true,
        cull_mode: None,
        ..plain
    }
}

/// All the food of this look as one mesh, whole and light.
pub(super) fn of(look: Look, models: &HashMap<&'static str, (Mesh, Image)>) -> Option<[Mesh; 2]> {
    let joined = |file: fn(&'static str) -> &'static str| {
        let foods = food_of(look).filter_map(|(name, place)| {
            Some(models.get(file(name))?.0.clone().transformed_by(place))
        });
        foods.reduce(|mut all, food| {
            all.merge(&food).ok();
            all
        })
    };
    Some([joined(|name| name)?, joined(|name| light_copy(name).unwrap_or(name))?])
}

/// Puts the food on each stall that has just got its models.
pub(super) fn serve(
    mut commands: Commands,
    looks: Res<Looks>,
    choice: Option<Res<QualityChoice>>,
    stalls: Query<(Entity, &Look), Added<Dressed>>,
) {
    let level = quality::now(choice);
    for (stall, &look) in &stalls {
        let Some((copies, skin)) = looks.food.get(&look) else { continue };
        for (copy, mesh) in copies.iter().enumerate() {
            commands.entity(stall).with_child((
                Food(copy),
                Streamed,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(skin.clone()),
                Food(copy).range(look, level),
                place_of(look),
            ));
        }
    }
}

/// Shows the food as the level that the player picked asks for.
pub(super) fn follow_the_tier(
    choice: Option<Res<QualityChoice>>,
    stalls: Query<&Look>,
    mut served: Query<(&Food, &ChildOf, &mut VisibilityRange)>,
) {
    let level = quality::now(choice);
    for (food, stall, mut shown) in &mut served {
        if let Ok(&look) = stalls.get(stall.parent()) {
            *shown = food.range(look, level);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_copy_of_the_food_shows_as_long_as_its_stall_leaves_a_place_for_it() {
        for look in Look::all().filter(|&look| food_of(look).next().is_some()) {
            for level in Level::ALL {
                let [whole, light] = [0, 1].map(|copy| Food(copy).range(look, level));
                assert_eq!(whole.end_margin, light.start_margin);
                assert!(light.start_margin.end <= light.end_margin.start, "{look:?} on {level:?}");
                assert_eq!(light.end_margin, fade(look.reach(level).whole));
            }
        }
    }
}
