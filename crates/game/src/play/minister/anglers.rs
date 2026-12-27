//! People who fish on the banks. They stay where they are.

use benskin_sim::riverside::anglers::anglers;
use bevy::prelude::*;

use crate::{
    bike::looking,
    ground::{Shape, Town},
};

/// Someone who fishes. Their feet are at the origin, and they look at the water, towards `-z`.
#[derive(Component, Debug, Clone, Copy)]
pub struct Angler;

pub(super) fn come(mut commands: Commands, town: Res<Town>, shape: Res<Shape>) {
    for it in anglers(&town.0) {
        let (x, z) = it.at;
        let place = Transform::from_xyz(x, shape.0.height(x, z), z)
            .with_rotation(looking(it.towards.into()));
        commands.spawn((Name::new("Angler"), Angler, place, Visibility::default()));
    }
}
