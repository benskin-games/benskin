//! The poles that lie on the maps where the player is not. They are kept as the text of the saved
//! game: how a cable lies depends on the houses of a map, and only one map is there at a time.

use benskin_sim::region::{Region, Texts};
use bevy::prelude::*;

use super::{FallenPoles, memory};
use crate::ground::Town;

/// What lies on the other maps, and the map that the player is on.
#[derive(Resource, Debug, Default)]
pub(super) struct Elsewhere {
    here: Option<Region>,
    pub(super) texts: Texts,
}

impl Elsewhere {
    /// Some nights go by on every map.
    pub(super) fn sleep(&mut self, nights: u32) {
        self.texts.change(|text| memory::sleep(text, nights));
    }
}

/// Each map keeps its own poles. What lay on the last one left with it, and the crew has the time to
/// put up a pole that is paid for. The same map comes again after a night, with other houses.
pub(super) fn change_the_map(
    town: Res<Town>,
    mut poles: ResMut<FallenPoles>,
    mut elsewhere: ResMut<Elsewhere>,
) {
    let here = town.0.region;
    let Some(last) = elsewhere.here.replace(here) else { return };
    let texts = std::mem::take(&mut elsewhere.texts);
    elsewhere.texts = texts.with(last, &memory::to_text(&poles.0));
    poles.0 = memory::read(elsewhere.texts.of(here), &town.0);
}
