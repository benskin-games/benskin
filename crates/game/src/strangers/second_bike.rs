//! The bike that rides behind some strangers. Where it goes is in `benskin_sim::bandit::Follower`.

use benskin_sim::{bandit::Follower, traffic::Manner};
use bevy::prelude::*;

use super::{OnBoard, Robbed};
use crate::{
    bike::{self, Bike},
    ground::{Shape, Town},
    riders::TaxiLook,
};

/// Someone who may ride behind the player while a stranger sits on his bike.
#[derive(Component, Debug)]
pub struct SecondBike {
    rule: Follower,
    /// The stranger on the player's bike.
    client: Entity,
    number: u32,
}

impl SecondBike {
    /// Behind the bike that carries this client. `stays` is for someone there by chance, in seconds.
    pub(super) fn behind(client: Entity, number: u32, stays: Option<f32>) -> Self {
        Self { rule: Follower::new(stays), client, number }
    }
}

type WhoFollows = (Entity, &'static mut SecondBike, Option<&'static mut Transform>);

/// The second bike rides where the player rode. It leaves when its stranger is no longer there.
pub(crate) fn follow(
    mut commands: Commands,
    time: Res<Time>,
    (town, shape): (Res<Town>, Res<Shape>),
    player: Single<&Transform, (With<Bike>, Without<SecondBike>)>,
    strangers: Query<&OnBoard>,
    mut says: MessageReader<super::Says>,
    mut robbed: MessageReader<Robbed>,
    mut bikes: Query<WhoFollows, Without<Bike>>,
) {
    let shows: Vec<_> = says
        .read()
        .filter(|said| said.moment == benskin_sim::story::Moment::SecondBike)
        .map(|said| said.who)
        .collect();
    let is_over = robbed.read().count() > 0;
    for (entity, mut bike, place) in &mut bikes {
        if shows.contains(&bike.client) {
            bike.rule.comes();
        }
        if !strangers.contains(bike.client) {
            bike.rule.leaves();
        }
        bike.rule.go(&town.0, player.translation.xz().into(), time.delta_secs());
        // Nobody sees it leave after a robbery: the picture is black.
        if is_over || bike.rule.is_gone() {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(((x, z), (ahead_x, ahead_z))) = bike.rule.place() else { continue };
        let there =
            bike::standing(&shape, x, z).looking_to(Vec3::new(ahead_x, 0.0, ahead_z), Vec3::Y);
        match place {
            Some(mut place) => *place = there,
            None => {
                let look = TaxiLook { number: bike.number, manner: Manner::Ordinary };
                commands.entity(entity).insert((
                    Name::new("Second bike"),
                    look,
                    there,
                    Visibility::default(),
                ));
            }
        }
    }
}
