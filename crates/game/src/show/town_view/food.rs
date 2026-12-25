//! The food at the stalls. It wears a picture of real skins, which all of it shares. So near the player
//! it is a mesh of its own beside the rest of the stall, whose colours are in its corners.

use std::collections::HashMap;

use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::{
    Dressed,
    light_copies::{food_of, light_copy},
    pictures::{self, Pictures},
    place_of,
};
use crate::{
    finish::ModelDetail,
    ground::Streamed,
    quality::{self, QualityChoice},
    town_detail::Grade,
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

/// The food of the thing that it is a child of.
#[derive(Component)]
pub(super) struct Food;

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

    /// The whole food or its light copy.
    fn copy(&self, look: Look, grade: Grade) -> Option<&Handle<Mesh>> {
        let [whole, light] = self.meshes.get(&look)?;
        Some(if grade == Grade::Plain { light } else { whole })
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
    (choice, asked): (Option<Res<QualityChoice>>, Res<ModelDetail>),
    stalls: Query<(Entity, &Look), Added<Dressed>>,
) {
    let level = quality::now(choice);
    for (stall, &look) in &stalls {
        let Some(mesh) = foods.copy(look, Grade::of(level, *asked)) else { continue };
        commands.entity(stall).with_child((
            Food,
            Streamed,
            Mesh3d(mesh.clone()),
            MeshMaterial3d(foods.skin.clone()),
            VisibilityRange::abrupt(0.0, look.reach(level).whole),
            place_of(look),
        ));
    }
}

/// Shows the copy of the level that the player picked.
pub(super) fn follow_the_tier(
    foods: Res<Foods>,
    (choice, asked): (Option<Res<QualityChoice>>, Res<ModelDetail>),
    stalls: Query<&Look>,
    mut served: Query<(&ChildOf, &mut VisibilityRange, &mut Mesh3d), With<Food>>,
) {
    let level = quality::now(choice);
    for (stall, mut shown, mut mesh) in &mut served {
        let Ok(&look) = stalls.get(stall.parent()) else { continue };
        *shown = VisibilityRange::abrupt(0.0, look.reach(level).whole);
        if let Some(right) = foods.copy(look, Grade::of(level, *asked)) {
            mesh.set_if_neq(Mesh3d(right.clone()));
        }
    }
}
