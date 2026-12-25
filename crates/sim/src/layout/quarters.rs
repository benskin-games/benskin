//! The quarters that fill the open country inside the ring of roads. Each one has its own file, so
//! that several people can build at the same time. `docs/reference/town-plan.md` says who has what.
//!
//! [`trunk`] holds the large roads that join them. A quarter starts at places on those roads.

use fastrand::Rng;

use super::{Point, lane, winding};
use crate::map::{Area, Place, Street, Zone};

mod campus;
mod fishers;
mod hill;
mod industry;
mod ministries;
mod plantation;
mod shortcuts;
mod stadium;
mod trunk;

pub(super) use shortcuts::{OPEN as SHORTCUTS, lanes as shortcuts};
pub(super) use trunk::{OPEN, POWER, TOLL, lanes as trunk_lanes};

/// Everything that one quarter brings to the map.
pub(super) struct Quarter {
    /// Its ground, and how its streets lie.
    pub(super) zone: Zone,
    /// Its middle, where its landmark stands, and its market if it has one.
    pub(super) places: Vec<Place>,
    /// Its streets, lane by lane.
    pub(super) lanes: Vec<Vec<Street>>,
}

/// The quarters, always in this order: the number of a lane depends on it.
pub(super) fn all(seed: u32) -> [Quarter; 7] {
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
    ]
}
