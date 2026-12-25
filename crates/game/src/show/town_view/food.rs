//! The food at the stalls. It wears a picture of real skins, which all of it shares. So near the player
//! it is a mesh of its own beside the rest of the stall, whose colours are in its corners.

use std::collections::HashMap;

use benskin_sim::quality::Level;
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::{
    Dressed,
    light_copies::{food_of, light_copy},
    pictures::{self, Pictures},
    place_of,
};
use crate::{
    ground::Streamed,
    quality::{self, QualityChoice},
    town_look::Look,
};

/// The start of the names of its files.
pub(super) const PICTURE: &str = "food";

/// The food of each look, whole and light, and what all of it wears.
#[derive(Resource)]
pub(super) struct Foods {
    pub(super) meshes: HashMap<Look, [Handle<Mesh>; 2]>,
    skin: Handle<StandardMaterial>,
}

/// The food of the thing that it is a child of: 0 is the whole one, and 1 its light copy.
#[derive(Component, Clone, Copy)]
pub(super) struct Food(usize);

impl Food {
    /// From how far it shows, and up to how far.
    fn range(self, look: Look, level: Level) -> VisibilityRange {
        let far = look.reach(level).whole;
        let near = Look::whole_food(level).min(far);
        if self.0 == 0 {
            VisibilityRange::abrupt(0.0, near)
        } else {
            VisibilityRange::abrupt(near, far)
        }
    }
}

impl Foods {
    pub(super) fn new(
        made: HashMap<Look, [Mesh; 2]>,
        pictures: &Pictures,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let made = made.into_iter();
        Self {
            meshes: made.map(|(look, both)| (look, both.map(|it| meshes.add(it)))).collect(),
            skin: materials.add(StandardMaterial {
                base_color_texture: pictures.of(PICTURE),
                // A ripe skin shines a little.
                perceptual_roughness: 0.65,
                // Leaves, cloth and bowls have no thickness.
                double_sided: true,
                cull_mode: None,
                ..default()
            }),
        }
    }
}

/// The picture that says how the food looks from far, where it has no picture.
pub(super) fn small_picture(assets: &AssetServer) -> Handle<Image> {
    pictures::open(assets, PICTURE, pictures::SIDES[0])
}

/// All the food of each look as one mesh, whole and light.
pub(super) fn of_the_looks(
    models: &HashMap<&'static str, (Mesh, Image)>,
) -> HashMap<Look, [Mesh; 2]> {
    let joined = |look: Look, file: fn(&'static str) -> &'static str| {
        let foods = food_of(look).filter_map(|(name, place)| {
            Some(models.get(file(name))?.0.clone().transformed_by(place))
        });
        foods.reduce(|mut all, food| {
            all.merge(&food).ok();
            all
        })
    };
    let light = |name| light_copy(name).unwrap_or(name);
    let both = |look| Some((look, [joined(look, |name| name)?, joined(look, light)?]));
    Look::all().filter_map(both).collect()
}

/// Puts the food on each stall that has just got its models.
pub(super) fn serve(
    mut commands: Commands,
    foods: Res<Foods>,
    choice: Option<Res<QualityChoice>>,
    stalls: Query<(Entity, &Look), Added<Dressed>>,
) {
    let level = quality::now(choice);
    for (stall, &look) in &stalls {
        for (copy, mesh) in foods.meshes.get(&look).into_iter().flatten().enumerate() {
            commands.entity(stall).with_child((
                Food(copy),
                Streamed,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(foods.skin.clone()),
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
    use benskin_sim::map::BuildingKind;

    use super::*;

    #[test]
    fn one_copy_of_the_food_shows_as_long_as_its_stall_leaves_a_place_for_it() {
        let stall = Look::Building(BuildingKind::Goods, 0);
        for level in [Level::Least, Level::Light, Level::Medium, Level::Strong, Level::Full] {
            let [whole, light] = [0, 1].map(|copy| Food(copy).range(stall, level));
            assert_eq!(whole.end_margin, light.start_margin);
            assert_eq!(light.end_margin.end, stall.reach(level).whole);
        }
    }
}
