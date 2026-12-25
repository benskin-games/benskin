//! The coats of the models that move: other pictures on the same shape.

use bevy::prelude::*;

use super::{Model, Models, Shown, Variant};

/// Gives its coat to each model that is new.
pub(super) fn wear_coats(
    mut commands: Commands,
    mut models: ResMut<Models>,
    assets: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    shown: Query<(Entity, &Model, Option<&Variant>), Added<Shown>>,
    children: Query<&Children>,
    painted: Query<&MeshMaterial3d<StandardMaterial>>,
) {
    for (entity, &model, variant) in &shown {
        let coats = model.coats();
        // This model has one coat, and only one of its three files holds it.
        let coat = if model.shine().is_some() {
            1
        } else {
            usize::from(variant.map_or(0, |it| it.coat)) % (coats.len() + 1)
        };
        let Some(texture) = coat.checked_sub(1).and_then(|at| coats.get(at)) else { continue };
        for part in children.iter_descendants(entity) {
            let Ok(paint) = painted.get(part) else { continue };
            // All zebus of one coat share one material.
            let made = models.coats.entry((model, coat)).or_insert_with(|| {
                let mut material = materials.get(&paint.0).cloned().unwrap_or_default();
                material.base_color = Color::WHITE;
                material.base_color_texture = Some(assets.load(*texture));
                if let Some(shine) = model.shine() {
                    material.metallic_roughness_texture = Some(assets.load(shine));
                    (material.perceptual_roughness, material.metallic) = (1.0, 1.0);
                }
                materials.add(material)
            });
            commands.entity(part).insert(MeshMaterial3d(made.clone()));
        }
    }
}
