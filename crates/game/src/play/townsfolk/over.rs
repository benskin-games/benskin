//! People who are out near a gate go on with what they do while the next map takes over.

use super::{Life, Together, leave};
use crate::travel::{Over, ThisMap};
use benskin_sim::townsfolk::Haunts;
use bevy::prelude::*;

pub(super) fn keep(over: Res<Over>, there: Query<&Together>) {
    there.iter().flat_map(|it| &it.bodies).for_each(|&body| over.keep(body));
}

/// Finds the places of the last map on this one. Those who stood at another one stay behind.
pub(super) fn go_on(
    mut commands: Commands,
    (map, over): (ThisMap, Res<Over>),
    mut life: ResMut<Life>,
    mut there: Query<(Entity, &mut Together)>,
) {
    let haunts: Haunts = map.part();
    let laid = over.laid();
    let before = std::mem::take(&mut *life);
    let find = |number: usize| {
        let old = before.haunts.all()[number];
        let at = laid.out(old.at);
        haunts.around(at, 0.0, 1.0).find(|&it| haunts.all()[it].is_same(old.kind, at))
    };
    for (entity, mut company) in &mut there {
        if let Some(haunt) = find(company.haunt) {
            company.haunt = haunt;
            company.rule = company.rule.clone().on(laid);
        } else {
            leave(&mut commands, entity, &company);
        }
    }
    let past = before.past.iter().filter_map(|(&number, &past)| Some((find(number)?, past)));
    *life = Life {
        past: past.collect(),
        number: before.number,
        player: before.player.map(|at| over.flat(at)),
        until_next_look: before.until_next_look,
        steps: before.steps,
        queue: Vec::new(),
        haunts,
    };
}
