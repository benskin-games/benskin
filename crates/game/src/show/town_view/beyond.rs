//! What stands behind each gate of the map. Its models load while the player rides to the gate, so
//! that the picture stays dark only for a moment there.

use bevy::prelude::*;

use super::{
    built::all_things,
    loading::Loading,
    near::{AT_THE_START, FIRST_RIDE, HALF_A_REGION, Standing, standing_on},
};
use crate::{
    ground::{Shape, Town},
    travel::{first_place, land},
    work::Work,
};

/// The models behind a gate load this far from it, in metres: 10 seconds of the fastest ride.
const BEFORE_A_GATE: f32 = 450.0;

/// The first things that a player sees on the next map.
#[derive(Debug, Clone)]
pub(super) struct Beyond {
    gate: Vec2,
    /// Where the player comes in there.
    pub(super) comes_in: Vec2,
    pub(super) standing: Vec<Standing>,
}

impl Beyond {
    /// How far the gate is from the player, in metres. Nothing when that is too far to load for it.
    pub(super) fn away(&self, player: Vec2) -> Option<f32> {
        Some(self.gate.distance(player)).filter(|away| *away < BEFORE_A_GATE)
    }
}

/// Looks behind all the gates of this map. To make a large map takes far longer than a frame.
pub(super) fn look(town: &Town) -> Work<Vec<Beyond>> {
    let (from, gates) = (town.0.region, town.0.gates.clone());
    Work::aside(move || {
        let mut all = Vec::with_capacity(gates.len());
        for gate in gates {
            let (map, relief) = land(gate.to);
            let shape = Shape(relief);
            let comes_in = first_place(&map, &shape, Some(from)).translation.xz();
            let mut standing = standing_on(&map, &all_things(&map, &shape));
            standing.retain(|thing| {
                thing.at.distance(comes_in) <= AT_THE_START + HALF_A_REGION + FIRST_RIDE
            });
            all.push(Beyond { gate: gate.at.into(), comes_in, standing });
        }
        all
    })
}

/// Goes on with the look behind the gates.
pub(super) fn know(mut loading: ResMut<Loading>) {
    if let Some(looking) = loading.looking.take_if(|looking| looking.is_ready()) {
        loading.beyond = looking.finish();
    }
}

#[cfg(test)]
mod tests {
    use benskin_sim::{quality::Level, region::Region};

    use super::*;
    use crate::town_view::near::needs_beyond;

    #[test]
    fn what_shows_behind_a_gate_loads_before_the_player_is_there() {
        let (map, _) = land(Region::FirstRoad);
        let gate = *map.gate_to(Region::MountainTown).unwrap();
        let looking = look(&Town(map));
        let beyond = looking.finish();
        assert!(beyond.iter().all(|it| !it.standing.is_empty()));

        let at = Vec2::from(gate.at);
        let near = needs_beyond(&beyond, at, Level::Light);
        assert!(!near.is_empty());
        assert!(near.iter().all(|(_, need)| need.loads() && !need.at_the_start));
        let inwards = Vec2::from(gate.inwards).normalize();
        assert!(needs_beyond(&beyond[..], at + inwards * 400.0, Level::Light).is_empty());
    }
}
