//! After a theft, some of those who wait beside the street are people who fish. They have a score to
//! settle too.

use bevy::prelude::*;

use super::{Met, Rivers};
use crate::{
    client::Passenger,
    on_foot::Player,
    riders::{OUT_OF_SIGHT, Waving},
    seeds::{Behaviour, Seeds, dice_at},
};
use benskin_sim::riverside::End;

type WhoWaits = (&'static Waving, &'static Transform, &'static mut Passenger);

/// Whoever comes to the street after a theft may be one of them, and whoever already waited out of sight.
/// Nobody changes before the eyes of the player.
pub(super) fn come(
    (rivers, seeds): (Res<Rivers>, Res<Seeds>),
    mut met: MessageReader<Met>,
    player: Player<Without<Waving>>,
    mut waiting: Query<WhoWaits>,
) {
    let was_robbed = met.read().any(|it| it.end == End::Stole);
    if !rivers.bond.wants_revenge() {
        return;
    }
    let eye = player.place().translation;
    for (waving, place, mut who) in &mut waiting {
        let is_hidden = place.translation.distance(eye) > OUT_OF_SIGHT;
        if !who.is_changed() && !(was_robbed && is_hidden) {
            continue;
        }
        let roll = dice_at(!seeds.of(Behaviour::TalkingFish), waving.number_of_turn()).f32();
        let is_free = *who != Passenger::Fisherman && !who.is_stranger() && !who.is_urgent();
        if is_free && rivers.bond.sends_a_fisherman(roll) {
            *who = Passenger::Fisherman;
        }
    }
}
