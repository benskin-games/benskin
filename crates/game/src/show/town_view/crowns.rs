//! The crowns that the game grows over a model which ends where its branches start. Each shows as far
//! as the model under it.

use benskin_sim::quality::Level;
use bevy::{camera::visibility::VisibilityRange, prelude::*};

use super::{looks::Looks, ranges::range};
use crate::{
    ground::Streamed,
    landmark_look,
    quality::{self, QualityChoice},
    town_look::Look,
};

/// One of the three looks of a crown: 0 is the nearest.
#[derive(Component)]
pub(super) struct Crown(u8);

/// Whether the crown of this look is there, or it needs none.
pub(super) fn is_ready(look: Look, looks: &Looks) -> bool {
    landmark_look::crown(look).is_none_or(|crown| looks.meshes.contains_key(&crown))
}

/// Puts the crown of this look, if it has one, on something that already shows its models.
pub(super) fn put(look: Look, looks: &Looks, level: Level, thing: &mut ChildSpawnerCommands) {
    let Some(grown) = landmark_look::crown(look) else { return };
    for (detail, mesh) in (0..).zip(looks.meshes.get(&grown).into_iter().flatten()) {
        let mut crown = thing.spawn((
            Crown(detail),
            Streamed,
            Mesh3d(mesh.clone()),
            range(look, detail, level, false),
            Transform::IDENTITY,
        ));
        looks.plants.put_on(&mut crown, grown, detail == 2);
    }
}

/// Another level shows it from another distance.
pub(super) fn follow_the_tier(
    choice: Option<Res<QualityChoice>>,
    looks: Query<&Look>,
    mut crowns: Query<(&Crown, &ChildOf, &mut VisibilityRange)>,
) {
    let level = quality::now(choice);
    for (crown, thing, mut shown) in &mut crowns {
        if let Ok(&look) = looks.get(thing.parent()) {
            *shown = range(look, crown.0, level, false);
        }
    }
}
