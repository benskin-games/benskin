//! Gives each quay the models of its wall and of its ship.

use benskin_sim::water::{Quay, WallPiece};
use bevy::prelude::*;

use crate::{
    ground::Berth,
    town_look::{Look, QuayLook},
};

/// Every part of a quay with a model, and where it is.
pub(super) fn parts(quay: &Quay) -> Vec<(Look, Transform)> {
    // A piece is as long as its place, so that no gap shows.
    let stretched = |piece: &WallPiece| Vec3::new(piece.length / Quay::PIECE.0, 1.0, 1.0);
    let walls = quay.walls();
    let walls = walls.iter().map(|it| (QuayLook::Wall, Berth::wall(it).with_scale(stretched(it))));
    let ship = (QuayLook::Ship, Berth(*quay).ship());
    walls.chain([ship]).map(|(look, place)| (Look::Quay(look), place)).collect()
}

pub(super) fn build(mut commands: Commands, quays: Query<(Entity, &Berth), Added<Berth>>) {
    for (entity, Berth(quay)) in &quays {
        commands.entity(entity).insert_if_new(Visibility::default()).with_children(|parent| {
            for (look, place) in parts(quay) {
                parent.spawn((look, place, Visibility::default()));
            }
        });
    }
}
