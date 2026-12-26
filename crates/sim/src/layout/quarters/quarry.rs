//! The quarry, beside the road to the toll: a hill that people cut away, dust, and trucks of sand.
//!
//! The good track goes around the pit. The short one goes through it, below the walls of rock and
//! past the machines.

use super::{Point, Standing};
use crate::map::{Building, BuildingKind, Life, Street};

/// The track of the trucks from the end of the pit, around it and out to the road.
const AROUND: [Point; 3] = [(1150.0, -800.0), (1006.0, -806.0), (1002.0, -1001.9)];
/// Through the pit. The file of the town has both tracks too.
const THROUGH: [Point; 3] = [(1150.0, -800.0), (1143.0, -936.0), (1138.0, -1007.9)];

fn track(points: &[Point; 3]) -> [Street; 2] {
    [0, 1].map(|part| Street::new(points[part], points[part + 1], 0.0, Life::Quarry))
}

/// What stands beside each part of the two tracks: on which side, how far along the track its middle
/// is, and how far from the middle of the track its front is, in metres.
pub(super) fn standing() -> impl Iterator<Item = Standing> {
    use BuildingKind::{
        Boulders, Conveyor, Digger, GravelHeap, QuarryCorner, QuarryFace, SandHeap, StoneBreakers,
        StoneCrusher, StoneScreen, Weighbridge, WheelLoader,
    };
    // Along the direction of the track.
    const RIGHT: f32 = 1.0;
    const LEFT: f32 = -1.0;
    let (around, through) = (track(&AROUND), track(&THROUGH));
    [
        (around[1], LEFT, 150.0, 8.6, Weighbridge),
        (around[0], LEFT, 72.0, 8.1, QuarryCorner),
        (around[1], LEFT, 40.0, 9.0, QuarryFace),
        (around[1], LEFT, 74.0, 9.0, QuarryFace),
        (through[0], RIGHT, 17.0, 9.0, Digger),
        (through[0], RIGHT, 45.0, 9.0, QuarryFace),
        (through[0], RIGHT, 78.0, 9.0, QuarryFace),
        (through[0], RIGHT, 111.0, 9.0, QuarryFace),
        (through[0], LEFT, 26.0, 9.0, Boulders),
        // The belt of the crusher ends above the screen, so the two never move apart.
        (through[0], LEFT, 46.9, 17.51, StoneCrusher),
        (through[0], LEFT, 62.0, 9.05, StoneScreen),
        (through[0], LEFT, 87.0, 9.5, Conveyor),
        (through[0], LEFT, 107.0, 10.0, WheelLoader),
        (through[0], LEFT, 121.0, 9.0, GravelHeap),
        (through[1], LEFT, 34.0, 8.6, StoneBreakers),
        (through[1], LEFT, 54.0, 8.6, SandHeap),
    ]
    .into_iter()
    .map(|(track, side, along, from, kind)| {
        let Building { area, towards, .. } = track.building(kind, side, along, from, 0);
        Standing { kind, at: area.middle(), towards }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Map;

    #[test]
    fn the_tracks_of_the_town_are_the_ones_that_everything_stands_beside() {
        let map = Map::first(21);
        for track in [track(&AROUND), track(&THROUGH)].iter().flatten() {
            assert!(map.streets.iter().any(|it| (it.from, it.to) == (track.from, track.to)));
        }
    }
}
