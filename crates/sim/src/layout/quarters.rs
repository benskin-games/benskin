//! The quarters that fill the open country inside the ring of roads. Each one has its own file, so
//! that several people can build at the same time. `docs/reference/town-plan.md` says who has what.
//!
//! [`trunk`] holds the large roads that join them. A quarter starts at places on those roads.

use std::f32::consts::FRAC_PI_8;

use fastrand::Rng;

use super::{Point, lane, winding};
use crate::map::{Area, BuildingKind, Crop, Object, ObjectKind, Place, Street, Zone};

mod campus;
mod fishers;
mod hill;
mod hospital;
mod industry;
mod ministries;
mod mosque;
mod plantation;
mod port;
mod quarry;
mod scrapyards;
mod shortcuts;
mod stadium;
mod trunk;

pub(crate) use hill::HILLS;
pub(super) use shortcuts::{OPEN as SHORTCUTS, lanes as shortcuts};
pub(super) use trunk::{OPEN, TOLL, lanes as trunk_lanes};

/// The large power lines, the first ones from the power station.
pub(crate) fn power_lines() -> &'static [&'static [Point]] {
    &trunk::POWER
}

/// Everything that one quarter brings to the map.
pub(super) struct Quarter {
    /// Its ground, and how its streets lie.
    pub(super) zone: Zone,
    /// Its middle, where its landmark stands, and its market if it has one.
    pub(super) places: Vec<Place>,
    /// Its streets, lane by lane.
    pub(super) lanes: Vec<Vec<Street>>,
}

/// Something that a quarter or another map puts at one spot, wherever its streets are.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Standing {
    pub(crate) kind: BuildingKind,
    /// The middle of its ground.
    pub(crate) at: Point,
    /// Which way its front looks: towards a street that is less than 20 m away.
    pub(crate) towards: (f32, f32),
}

/// Rows of one plant.
pub(crate) struct Field {
    pub(super) plant: Crop,
    pub(super) area: Area,
    /// From one plant to the next, in metres.
    pub(super) apart: f32,
}

impl Field {
    pub(super) fn plants(&self) -> impl Iterator<Item = Object> {
        let Area { low, high } = self.area;
        let steps = |from: f32, to: f32| 0..=((to - from) / self.apart) as u16;
        steps(low.0, high.0).flat_map(move |column| {
            steps(low.1, high.1).map(move |row| {
                // Nobody plants with a ruler, but the rows of tea are cut as one hedge.
                let aside = |by: u16| match self.plant {
                    Crop::Tea => 0.0,
                    _ => f32::from((column * by + row * 5) % 7) * 0.15 - 0.45,
                };
                let at = (
                    low.0 + self.apart * f32::from(column) + aside(3),
                    low.1 + self.apart * f32::from(row) + aside(4),
                );
                // Bushes of one shape look different when each one is turned.
                let towards = match self.plant {
                    Crop::Coffee => (f32::from((column * 5 + row * 3) % 16) * FRAC_PI_8).sin_cos(),
                    _ => (0.0, 1.0),
                };
                Object { kind: ObjectKind::Crop(self.plant), at, towards }
            })
        })
    }
}

/// What stands at one spot in each quarter. A quarter adds its list here.
pub(super) fn standing() -> impl Iterator<Item = Standing> {
    let lists = [
        hill::STANDING.as_slice(),
        plantation::STANDING.as_slice(),
        ministries::STANDING.as_slice(),
        fishers::STANDING.as_slice(),
    ];
    lists.into_iter().flatten().copied()
}

/// The plants of all fields, row by row. A quarter adds its fields here.
pub(super) fn plants() -> impl Iterator<Item = Object> {
    [plantation::FIELDS.as_slice()].into_iter().flatten().flat_map(Field::plants)
}

/// The quarters, always in this order: the number of a lane depends on it.
pub(super) fn all(seed: u32) -> [Quarter; 12] {
    // Each has its own numbers, so a change in one quarter moves no lane of another.
    let rng = |own: u64| Rng::with_seed(u64::from(seed) ^ own);
    [
        hill::quarter(&mut rng(0x201)),
        campus::quarter(),
        ministries::quarter(),
        industry::quarter(),
        stadium::quarter(),
        plantation::quarter(),
        fishers::quarter(),
        hospital::quarter(),
        mosque::quarter(&mut rng(0x203)),
        port::quarter(),
        quarry::quarter(),
        scrapyards::quarter(),
    ]
}
