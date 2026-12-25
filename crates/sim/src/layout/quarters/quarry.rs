//! The quarry, behind the housing estate: a hill that people cut away, dust, and trucks of sand.
//!
//! The good track goes around the pit. The short one goes through it, below the walls of rock and
//! past the machines.

use super::{Area, Point, Quarter, Standing, Zone, lane};
use crate::{
    map::{Building, BuildingKind, Layout, Life, Place, PlaceKind, Street},
    soil::Soil,
};

/// Its ground.
const AREA: Area = Area { low: (970.0, -680.0), high: (1190.0, -340.0) };

/// The track of the trucks, from the estate around the cut and down to the hospital.
const AROUND: [Point; 5] =
    [(920.0, -550.0), (1010.0, -560.0), (1120.0, -600.0), (1140.0, -480.0), (1130.0, -280.0)];
/// Through the cut.
const THROUGH: [Point; 3] = [(1010.0, -560.0), (1050.0, -430.0), (1130.0, -280.0)];

fn around() -> Vec<Street> {
    lane(&AROUND, 0.15, Life::Quiet)
}

fn through() -> Vec<Street> {
    lane(&THROUGH, 0.05, Life::OpenRoad)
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
    let (around, through) = (around(), through());
    [
        (around[0], RIGHT, 62.0, 8.6, Weighbridge),
        (around[1], LEFT, 62.0, 8.1, QuarryCorner),
        (around[2], LEFT, 56.0, 9.0, QuarryFace),
        (around[2], LEFT, 90.0, 9.0, QuarryFace),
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

pub(super) fn quarter() -> Quarter {
    let places = vec![Place { kind: PlaceKind::Quarry, at: AROUND[1] }];
    Quarter {
        places,
        zone: Zone { area: AREA, layout: Layout::Winding, soil: Soil::RedClay },
        lanes: vec![around(), through()],
    }
}
