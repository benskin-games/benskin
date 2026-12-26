//! What the game knows of each look that is there: its meshes, its picture and its wheels.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{Rolling, making::Made, mipmaps::Shrinking};
use crate::{
    finish::{Finished, TownPaint},
    flora::{Leafy, PlantPaint},
    town_look::Look,
};

/// The food of one look, whole and light, and what it wears.
pub(super) type Food = ([Handle<Mesh>; 2], Handle<StandardMaterial>);

/// The meshes of each look, from near to far, and the material that they share.
#[derive(Resource)]
pub(super) struct Looks {
    pub(super) meshes: HashMap<Look, [Handle<Mesh>; 3]>,
    pub(super) patches: HashMap<Look, Handle<Mesh>>,
    pub(super) paint: Handle<Finished>,
    pub(super) leaves: Handle<Leafy>,
    /// For the plain copy of a parasol, and for the round one, which is larger.
    pub(super) cloth: HashMap<Look, [Handle<Mesh>; 2]>,
    /// Adds light to what is behind it.
    pub(super) shine: Handle<StandardMaterial>,
    /// The glass of a lamp that is on, in the colours of its corners.
    pub(super) lit: Handle<StandardMaterial>,
    /// The materials of the looks that have a texture. Those that wear the same picture share one.
    pub(super) textured: HashMap<Look, Handle<StandardMaterial>>,
    pub(super) rolling: HashMap<Look, Rolling<Handle<Mesh>>>,
    /// The food of each look, whole and light, and what it wears.
    pub(super) food: HashMap<Look, Food>,
    papers: HashMap<Handle<Image>, Handle<StandardMaterial>>,
}

impl FromWorld for Looks {
    fn from_world(world: &mut World) -> Self {
        let paint = world.resource::<TownPaint>().0.clone();
        let leaves = world.resource::<PlantPaint>().0.clone();
        let shine = StandardMaterial { alpha_mode: AlphaMode::Add, unlit: true, ..default() };
        Self {
            meshes: HashMap::new(),
            patches: HashMap::new(),
            paint,
            leaves,
            cloth: HashMap::new(),
            shine: world.resource_mut::<Assets<StandardMaterial>>().add(shine),
            lit: world
                .resource_mut::<Assets<StandardMaterial>>()
                .add(StandardMaterial { unlit: true, ..default() }),
            textured: HashMap::new(),
            rolling: HashMap::new(),
            food: HashMap::new(),
            papers: HashMap::new(),
        }
    }
}

impl Looks {
    /// Takes in what shows this look.
    pub(super) fn know(
        &mut self,
        look: Look,
        made: Made,
        (meshes, materials): (&mut Assets<Mesh>, &mut Assets<StandardMaterial>),
        shrinking: &mut Shrinking,
    ) {
        let Made { meshes: details, patch, cloth, paint, rolling, food, .. } = made;
        self.meshes.insert(look, details.map(|mesh| meshes.add(mesh)));
        self.patches.extend(patch.map(|mesh| (look, meshes.add(mesh))));
        self.cloth.extend(cloth.map(|copies| (look, copies.map(|mesh| meshes.add(mesh)))));
        self.rolling.extend(rolling.map(|rolling| (look, rolling.kept(|part| meshes.add(part)))));
        let mut paper_with = |paint: StandardMaterial| {
            let picture = paint.base_color_texture.clone()?;
            let paper = self.papers.entry(picture).or_insert_with_key(|picture| {
                shrinking.add(picture.clone());
                materials.add(paint)
            });
            Some(paper.clone())
        };
        self.textured.extend(paint.and_then(&mut paper_with).map(|paper| (look, paper)));
        if let Some((copies, skin)) = food
            && let Some(skin) = paper_with(skin)
        {
            self.food.insert(look, (copies.map(|mesh| meshes.add(mesh)), skin));
        }
    }

    /// Lets go of this look. What still shows it keeps its meshes until it goes away too.
    pub(super) fn forget(&mut self, look: Look) {
        self.meshes.remove(&look);
        self.patches.remove(&look);
        self.cloth.remove(&look);
        self.rolling.remove(&look);
        let wore_a_picture =
            [self.textured.remove(&look).is_some(), self.food.remove(&look).is_some()];
        if wore_a_picture.contains(&true) {
            let Self { papers, textured, food, .. } = self;
            let skins = || food.values().map(|(_, skin)| skin);
            papers.retain(|_, paper| textured.values().chain(skins()).any(|worn| worn == paper));
        }
    }
}
